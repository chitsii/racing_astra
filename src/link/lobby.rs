//! Rematch negotiation. Each side owns its car. Race conditions belong to
//! the host and have a revision so crossed votes cannot start different races.
use super::{Setup,Choice,Mode};
use serde::{Serialize,Deserialize};

#[derive(Clone,Copy,Debug,Default,PartialEq,Eq,Serialize,Deserialize)]
struct Rules{
    track:usize,reverse:bool,weather:usize,laps:usize,rule:crate::race::Rule,
}
impl From<Setup> for Rules{
    fn from(s:Setup)->Self{Self{track:s.track,reverse:s.reverse,weather:s.weather,laps:s.laps,rule:s.rule}}
}
#[derive(Clone,Copy,Debug,Serialize,Deserialize)]
pub struct Offer{
    rules:Rules,car:Choice,revision:u32,ready:bool,
}
impl Offer {
    pub fn frame(self)->Vec<u8>{
        let mut data=vec![0];
        data.extend(postcard::to_allocvec(&self).expect("serializable setup"));
        data[0]=u8::try_from(data.len()-1).expect("small lobby message");
        data
    }
}
#[derive(Clone,Copy,Debug,Default)]
pub struct Lobby{
    pub setup:Setup,
    pub ready:[bool;2],
    revision:u32,
}
impl Lobby {
    pub fn new(setup:Setup)->Self{Self{setup,..Default::default()}}
    pub fn propose(self,who:usize,next:Setup,ready:bool)->Offer{
        let rules=if who==0{next.into()}else{self.setup.into()};
        let change=rules!=Rules::from(self.setup);
        Offer{rules,car:next.players[who],revision:self.revision.wrapping_add(change as u32),ready}
    }
    pub fn apply(&mut self,who:usize,o:Offer)->bool{
        if self.ready[who]||!o.car.valid(){return false}
        let rules=Rules::from(self.setup);
        if who==0{
            let changed=o.rules!=rules;
            if o.revision!=self.revision.wrapping_add(changed as u32){return false}
            if changed{
                let r=o.rules;
                let setup=Setup{mode:Mode::Duel,track:r.track,reverse:r.reverse,weather:r.weather,laps:r.laps,rule:r.rule,..self.setup};
                if !setup.valid(){return false}
                self.setup=setup;
                self.ready[1]=false;
                self.revision=o.revision;
            }
        }
        self.setup.players[who]=o.car;
        // A guest may have confirmed the old course before the host's change
        // arrived. Keep the vehicle but wait for consent to the new conditions.
        self.ready[who]=o.ready&&o.revision==self.revision&&o.rules==Rules::from(self.setup);
        true
    }
    pub fn agreed(&self)->bool{self.ready==[true,true]}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossed_votes_need_current_course(){
        let init=Setup{mode:Mode::Duel,..Default::default()};
        let mut left=Lobby::new(init);
        let mut right=left;
        let mut car=init;car.players[1].model=4;
        let a=left.propose(0,Setup{track:3,weather:5,..init},true);
        let b=right.propose(1,car,true);
        for (side,proposals) in [(&mut left,[(0,a),(1,b)]),(&mut right,[(1,b),(0,a)])]{
            for (id,p) in proposals{
                let bytes=p.frame();
                assert_eq!(bytes[0]as usize,bytes.len()-1);
                assert!(bytes.len()<24);
                assert!(side.apply(id,postcard::from_bytes(&bytes[1..]).unwrap()));
            }
            assert_eq!(side.ready,[true,false]);
            assert_eq!(side.setup.track,3);
            assert_eq!(side.setup.players[1].model,4);
        }
        let accept=right.propose(1,car,true);
        for side in [&mut left,&mut right]{
            assert!(side.apply(1,accept));
            assert!(side.agreed());
            assert!(!side.apply(0,a));
            assert_eq!(side.setup.weather,5);
        }
        assert_eq!(postcard::to_allocvec(&left.setup).unwrap(),postcard::to_allocvec(&right.setup).unwrap());
    }
    #[test]
    fn returning_to_same_rules_requires_fresh_vote(){
        let s=Setup{mode:Mode::Duel,..Default::default()};
        let mut room=Lobby::new(s);
        let late=room.propose(1,s,true);
        assert!(room.apply(0,room.propose(0,Setup{reverse:true,..s},false)));
        assert!(room.apply(0,room.propose(0,s,true)));
        assert!(room.apply(1,late));
        assert!(!room.agreed());
        let mut invalid=room.propose(1,s,true);
        invalid.car.paint=usize::MAX;
        assert!(!room.apply(1,invalid));
        assert!(!room.agreed());
    }
}
