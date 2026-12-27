//! Session discovery, mutual endpoint authentication and low-latency transport.
//! The game thread never waits on a network operation. Only a two-player duel starts a worker.
use crate::race::{Setup,Choice,Mode};
use std::{sync::mpsc::{Receiver,SyncSender,sync_channel},time::{Duration,Instant}};
use iroh::{Endpoint,EndpointId,SecretKey,endpoint::{Connection,presets}};
use tokio::{sync::{mpsc,oneshot},time::{sleep,timeout}};
use rand::Rng;

mod lobby;
pub use lobby::{Lobby,Offer};
const PROTOCOL:&[u8]=b"astra-coastal/duel/15";
const ALPHABET:&[u8]=b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
pub fn new_password()->String{
    let mut rng=rand::rng();
    (0..14).map(|_|ALPHABET[rng.random_range(0..ALPHABET.len())] as char).collect()
}
fn keys(pass:&str)->[SecretKey;2]{
    let mut seed=[0u8;64];
    argon2::Argon2::default().hash_password_into(pass.as_bytes(),b"ASTRA duel room / 01",&mut seed).expect("fixed key size");
    [0,32].map(|start|SecretKey::from_bytes(seed[start..start+32].try_into().unwrap()))
}

#[derive(Debug)]
pub enum Update {
    Searching, Linked(Setup), Start(Instant), Input(Vec<u8>),
    Info{ping:u32,direct:bool}, Offer(Offer), Left, Failed,
}
enum Out {Loaded, Packet(Vec<u8>),Offer(Offer)}
pub struct Link{
    pub me:usize,
    tx:mpsc::Sender<Out>,
    rx:Receiver<Update>,
    terminated:std::cell::Cell<bool>,
    cancel:Option<oneshot::Sender<()>>,
}
#[derive(Clone,Copy,Default,Debug,PartialEq,Eq,serde::Serialize,serde::Deserialize)]
pub enum Network{
    #[default] Auto,
    Lan,
    Relay,
}
impl Network{
    pub fn label(self)->&'static str{match self{Self::Auto=>"自動",Self::Lan=>"LAN 限定",Self::Relay=>"中継のみ"}}
}
#[derive(Clone,Copy)]
struct Discovery { public:bool, lan:bool, relay_only:bool }
impl From<Network> for Discovery{
    fn from(net:Network)->Self{
        Self{public:net!=Network::Lan,lan:net!=Network::Relay,relay_only:net==Network::Relay}
    }
}
impl Drop for Link{fn drop(&mut self){if let Some(s)=self.cancel.take(){let _=s.send(());}}}
impl Link{
    pub fn open(pass:String,me:usize,settings:Setup,net:Network)->Self{
        Self::create(pass,me,settings,net.into())
    }
    fn create(pass:String,me:usize,settings:Setup,discovery:Discovery)->Self{
        let (out,rx)=sync_channel(192);
        let (tx,mut input)=mpsc::channel(24);
        let (stop,quit)=oneshot::channel();
        std::thread::spawn(move ||{
            let Ok(rt)=tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()
                else {let _=out.try_send(Update::Failed);return;};
            let ids=keys(&pass);
            drop(pass);
            let expected=ids[1-me].public();
            rt.block_on(async move{
                let mut builder=if discovery.public {Endpoint::builder(presets::N0)}else{Endpoint::builder(presets::Minimal)};
                if discovery.relay_only {builder=builder.clear_ip_transports();}
                builder=builder.secret_key(ids[me].clone()).alpns(vec![PROTOCOL.to_vec()]);
                let Ok(ep)=builder.bind().await else{let _=out.try_send(Update::Failed);return};
                if discovery.lan && let Ok(announce)=iroh_mdns_address_lookup::MdnsAddressLookup::builder()
                    .service_name("astragt").build(ep.id()) && let Ok(lookup)=ep.address_lookup(){lookup.add(announce);}
                let _=out.try_send(Update::Searching);
                tokio::select!{
                    _=quit=>{},
                    result=session(&ep,me,settings,expected,&out,&mut input)=>{
                        if result.is_err(){let _=out.try_send(Update::Failed);}
                    }
                }
                ep.close().await;
            });
            rt.shutdown_timeout(Duration::from_secs(1));
        });
        Self{me,tx,rx,terminated:std::cell::Cell::new(false),cancel:Some(stop)}
    }
    pub fn read(&self)->Option<Update>{
        if self.terminated.get(){return None}
        let event=match self.rx.try_recv(){
            Ok(e)=>e,
            Err(std::sync::mpsc::TryRecvError::Empty)=>return None,
            // The bounded queue can be full when a session ends while the window is blocked.
            Err(std::sync::mpsc::TryRecvError::Disconnected)=>Update::Failed,
        };
        self.terminated.set(matches!(event,Update::Failed|Update::Left));
        Some(event)
    }
    pub fn loaded(&self){let _=self.tx.try_send(Out::Loaded);}
    pub fn offer(&self,o:Offer)->bool{self.tx.try_send(Out::Offer(o)).is_ok()}
    pub fn send(&self,p:Vec<u8>){let _=self.tx.try_send(Out::Packet(p));}
}
type Net<T>=Result<T,Box<dyn std::error::Error+Send+Sync>>;
async fn meet(ep:&Endpoint,me:usize,expected:EndpointId)->Net<Connection>{
    if me==0{
        loop{
            let incoming=ep.accept().await.ok_or("closed")?;
            let Ok(Ok(conn))=timeout(Duration::from_secs(4),async{incoming.await}).await else{continue};
            if conn.remote_id()==expected {return Ok(conn)}
            conn.close(1u32.into(),b"closed");
        }
    }else{
        loop{
            if let Ok(Ok(conn))=timeout(Duration::from_secs(9),ep.connect(expected,PROTOCOL)).await{return Ok(conn)}
            sleep(Duration::from_millis(620)).await;
        }
    }
}
async fn session(ep:&Endpoint,me:usize,mut settings:Setup,expected:EndpointId,out:&SyncSender<Update>,input:&mut mpsc::Receiver<Out>)->Net<()>{
    let conn=timeout(Duration::from_secs(if me==0{600}else{65}),meet(ep,me,expected)).await??;
    let host=me==0;
    let mut ctrl=timeout(Duration::from_secs(12),async{
        let(mut send,mut recv)=if host{conn.accept_bi().await?}else{conn.open_bi().await?};
        let read=async |rx:&mut iroh::endpoint::RecvStream|->Net<Vec<u8>>{
            let mut len=[0;2];rx.read_exact(&mut len).await?;
            let n=u16::from_le_bytes(len)as usize;
            if n>2048{return Err("bad hello".into())}
            let mut buf=vec![0;n];rx.read_exact(&mut buf).await?;Ok(buf)
        };
        if host{
            let c:Choice=serde_json::from_slice(&read(&mut recv).await?)?;
            if !c.valid(){return Err("bad car".into())}
            settings.players[1]=c;settings.mode=Mode::Duel;
            let bytes=serde_json::to_vec(&settings)?;
            send.write_all(&(bytes.len()as u16).to_le_bytes()).await?;send.write_all(&bytes).await?;
        }else{
            let choice=settings.players[0];
            let bytes=serde_json::to_vec(&choice)?;
            send.write_all(&(bytes.len()as u16).to_le_bytes()).await?;send.write_all(&bytes).await?;
            settings=serde_json::from_slice(&read(&mut recv).await?)?;
            if settings.mode!=Mode::Duel||!settings.valid() || serde_json::to_vec(&settings.players[1])?!=bytes{
                return Err("bad setup".into());
            }
        }
        Net::Ok((send,recv))
    }).await??;
    let mut round=0u8;
    'rematch: loop{
    round=round.wrapping_add(1);
    out.try_send(Update::Linked(settings))?;
    // Only start after both machines finished building their local track and graphics.
    timeout(Duration::from_secs(75),async{
        loop{match input.recv().await{Some(Out::Loaded)=>break,None=>return Err("closed".into()),_=>()}}
        ctrl.0.write_all(&[0x71]).await?;
        let mut token=[0u8];ctrl.1.read_exact(&mut token).await?;
        if token!=[0x71]{return Err("bad readiness".into())}
        if host{
            let mut best=Duration::from_millis(1400);
            for k in 0..6{
                let t=Instant::now();
                ctrl.0.write_all(&[k]).await?;ctrl.1.read_exact(&mut token).await?;
                best=best.min(t.elapsed());
                if token[0]!=k{return Err("bad ping".into())}
            }
            let wait=Duration::from_millis(900);
            let when=Instant::now()+wait;
            ctrl.0.write_all(&((wait-best/2).as_micros()as u32).to_le_bytes()).await?;
            out.try_send(Update::Start(when))?;
        }else{
            for _ in 0..6{ctrl.1.read_exact(&mut token).await?;ctrl.0.write_all(&token).await?}
            let mut b=[0;4];ctrl.1.read_exact(&mut b).await?;
            let wait=u32::from_le_bytes(b).min(900_000);
            out.try_send(Update::Start(Instant::now()+Duration::from_micros(wait as u64)))?;
        }
        Net::Ok(())
    }).await??;
    let mut report=tokio::time::interval(Duration::from_millis(500));
    let mut last=Instant::now();
    let mut lobby=Lobby::new(settings);
    let mut header=[0u8];
    loop {
        tokio::select!{
            resp=ctrl.1.read(&mut header)=>{
                if resp?!=Some(1)||header[0]==0{break}
                let mut bytes=[0u8;255];
                let payload=&mut bytes[..header[0]as usize];
                timeout(Duration::from_secs(5),ctrl.1.read_exact(payload)).await??;
                let proposal:Offer=postcard::from_bytes(payload)?;
                if !lobby.apply(1-me,proposal){return Err("invalid rematch proposal".into())}
                out.try_send(Update::Offer(proposal))?;
            },
            item=input.recv()=>match item{
                Some(Out::Packet(mut p))=>{p.push(round);conn.send_datagram(p.into())?;},
                Some(Out::Offer(proposal))=>{
                    if !lobby.apply(me,proposal){return Err("stale rematch proposal".into())}
                    ctrl.0.write_all(&proposal.frame()).await?;
                }
                Some(Out::Loaded)=>(),
                None=>break,
            },
            res=conn.read_datagram()=>match res{
                Ok(bytes)=>{if (2..=crate::rollback::MAX_MESSAGE+1).contains(&bytes.len())&&bytes.last()==Some(&round){last=Instant::now();let _=out.try_send(Update::Input(bytes[..bytes.len()-1].to_vec()));}},
                Err(_)=>break,
            },
            _=report.tick()=>{
                if last.elapsed()>Duration::from_secs(12){break}
                if let Some(p)=conn.paths().iter().find(|p|p.is_selected()){
                    let _=out.try_send(Update::Info{ping:p.rtt().as_millis().min(9999) as u32,direct:p.is_ip()});
                }
            },
            _=conn.closed()=>break,
            new=ep.accept()=>{if let Some(n)=new{n.refuse();}else{break;}}
        }
        if lobby.agreed(){settings=lobby.setup;continue 'rematch}
    }
    break;
    }
    let _=out.try_send(Update::Left);
    Ok(())
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn different_rooms(){
        let p=new_password();let a=keys(&p);let b=keys(&p);let c=keys(&new_password());
        assert_eq!(a[0].public(),b[0].public());assert_ne!(a[0].public(),a[1].public());assert_ne!(b[0].public(),c[0].public());
    }
    #[test] fn full_queue_on_disconnect(){
        let (tx,_)=mpsc::channel(1);let(out,rx)=sync_channel(1);
        let link=Link{me:0,tx,rx,terminated:std::cell::Cell::new(false),cancel:None};
        out.try_send(Update::Searching).unwrap();assert!(out.try_send(Update::Left).is_err());
        drop(out);
        assert!(matches!(link.read(),Some(Update::Searching)));
        assert!(matches!(link.read(),Some(Update::Failed)));assert!(link.read().is_none());
    }
    fn two_endpoints(lan:bool,relay_only:bool){
        let p=new_password();let start=Instant::now();
        let config=Discovery{public:!lan, lan, relay_only};
        let a=Link::create(p.clone(),0,Setup{track:2,laps:3,..Default::default()},config);
        let mut s=Setup::default();s.players[0].model=2;
        let b=Link::create(p,1,s,config);
        let mut connected=[None;2];let mut count=[0,0];let mut metric=[None;2];
        while start.elapsed().as_secs()<50{
            for (i,link) in [&a,&b].into_iter().enumerate(){
                while let Some(event)=link.read(){
                    match event{
                        Update::Searching=>println!("peer {i} searching at {:?}",start.elapsed()),
                        Update::Linked(settings)=>{
                            println!("peer {i} agreed at {:?}",start.elapsed());
                            assert_eq!(settings.track,2);assert_eq!(settings.players[1].model,2);link.loaded();
                        }
                        Update::Start(at)=>connected[i]=Some(at),
                        Update::Input(bytes)=>{assert_eq!(bytes,[1-i as u8,41,18]);count[i]+=1;},
                        Update::Info{ping,direct}=>metric[i]=Some((ping,direct)),
                        e=>panic!("early close {e:?}"),
                    }
                }
                if connected[i].is_some(){link.send(vec![i as u8,41,18]);}
            }
            if count.iter().all(|&n|n>50){break}
            std::thread::sleep(Duration::from_millis(33));
        }
        println!("packets {count:?}, rtt & direct {metric:?}");
        assert!(count.iter().all(|&n|n>=50));
        if relay_only||lan {assert!(metric.iter().all(|x|x.is_some_and(|(_,direct)|direct!=relay_only)));}
        let x=connected[0].unwrap();let y=connected[1].unwrap();
        println!("countdown skew {:?}",x.max(y)-x.min(y));
        assert!(x.max(y)-x.min(y)<Duration::from_millis(180));
    }
    #[test]#[ignore="opens two local network endpoints"]fn local_pair(){two_endpoints(true,false)}
    #[test]#[ignore="uses public iroh address discovery"]fn public_pair(){two_endpoints(false,false)}
    #[test]#[ignore="uses public iroh discovery and relay"]fn relay_pair(){two_endpoints(false,true)}
    #[test]
    #[ignore="opens three local peers, only two may race"]
    fn full_room_stays_two(){
        let p=new_password();
        let a=Link::open(p.clone(),0,Setup::default(),Network::Lan);
        let b=Link::open(p.clone(),1,Setup::default(),Network::Lan);
        let mut running=[false;2];
        let mut packets=[0u32;2];
        let mut late=None;
        let mut joined=Instant::now();
        while joined.elapsed()<Duration::from_secs(35){
            for (i,link) in [&a,&b].into_iter().enumerate(){
                while let Some(event)=link.read(){
                    match event{
                        Update::Linked(settings)=>{assert_eq!(settings.count(),2);link.loaded();}
                        Update::Start(_)=>{assert!(!running[i]);running[i]=true;}
                        Update::Input(p)=>{assert_eq!(p,[1-i as u8,99]);packets[i]+=1;}
                        Update::Failed|Update::Left=>panic!("the racing pair disconnected"),
                        _=>()
                    }
                }
                if running[i]{link.send(vec![i as u8,99]);}
            }
            if late.is_none()&&packets.iter().all(|&n|n>=12){
                late=Some(Link::open(p.clone(),1,Setup::default(),Network::Lan));
                packets=[0;2];joined=Instant::now();
            }
            if let Some(c)=&late{
                while let Some(event)=c.read(){
                    assert!(!matches!(event,Update::Linked(_)|Update::Start(_)|Update::Input(_)));
                }
                if joined.elapsed()>=Duration::from_secs(8){break}
            }
            std::thread::sleep(Duration::from_millis(33));
        }
        println!("Room limit, original pair exchanged {packets:?} while rejecting third peer");
        assert!(late.is_some()&&packets.iter().all(|&n|n>=115));
    }
}
