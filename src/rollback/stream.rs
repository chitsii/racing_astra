//! Self-contained input datagrams. Each begins with a neutral previous
//! word, so losing a packet never invalidates the next. One tag covers
//! 1–16 repeated ticks and the mask of fields that changed in this run.
use super::*;

pub(super) fn encode(data:&mut Vec<u8>,frames:impl ExactSizeIterator<Item=Word>){
    debug_assert!(frames.len()<=MAX_INPUTS as usize);
    data.push(frames.len()as u8);
    let mut tag=data.len();
    let mut prev=Word::default();
    for frame in frames{
        if frame==prev&&tag<data.len()&&data[tag]<0xf0{
            data[tag]+=0x10;
            continue
        }
        tag=data.len();data.push(0);
        for i in 0..4{
            if prev.0[i]!=frame.0[i]{data[tag]|=1<<i;data.push(frame.0[i]);}
        }
        prev=frame;
    }
}
pub(super) fn decode(mut data:&[u8],out:&mut [Word])->bool{
    let mut word=Word::default();
    let mut next=0;
    while let Some((&tag,rest))=data.split_first(){
        data=rest;
        let end=next+1+(tag>>4)as usize;
        if end>out.len(){return false}
        for i in 0..4{
            if tag&(1<<i)!=0{
                let Some((&value,tail))=data.split_first()else{return false};
                word.0[i]=value;data=tail;
            }
        }
        if word.0[0]==128||word.0[3]&0xc0!=0{return false}
        out[next..end].fill(word);
        next=end;
    }
    next==out.len()
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn arbitrary_runs_are_self_contained_and_detect_truncation(){
        let mut seed=911u32;
        let mut sample=||{
            seed=seed.wrapping_mul(22695477).wrapping_add(1);
            (seed>>16)as u8
        };
        for n in 0..=MAX_INPUTS as usize{
            let mut src=vec![Word::default();n];let mut dst=src.clone();
            for i in 0..n{
                let mut w=if i==0{Word::default()}else{src[i-1]};
                match sample()%7{
                    0=>w.0[0]=sample().min(127),
                    1=>w.0[1]=sample(),
                    2=>w.0[2]=sample(),
                    3=>w.0[3]=sample()&0x3f,
                    4=>w=Word([255,sample(),sample(),sample()&63]),
                    _=>{}
                }
                src[i]=w;
            }
            let mut data=vec![];encode(&mut data,src.iter().copied());
            assert_eq!(data[0]as usize,n);
            assert!(data.len()<=1+5*n);
            assert!(decode(&data[1..],&mut dst));
            assert_eq!(src,dst);
            for i in 1..data.len(){assert!(!decode(&data[1..i],&mut dst));}
            data.push(0);assert!(!decode(&data[1..],&mut dst));
        }
        let mut full=vec![];
        encode(&mut full,[Word([0,255,0,0]);MAX_INPUTS as usize].into_iter());
        assert!(full.len()<=13);
        assert!(!decode(&[8,64],&mut [Word::default()]));
        assert!(!decode(&[1,128],&mut [Word::default()]));
    }
}
