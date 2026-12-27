//! Race line selection for CPU cars. A driver sees which arm is up,
//! his own fuel and the other cars. The only outputs are steering,
//! throttle, brake, boost and the normal jump button.
use super::*;
use crate::car::action::COST;
impl Lines{
    pub(crate) fn drive(&self,t:&Track,s:&Setup,index:usize,c:&Car,mut key:Input)->Input{
        let next=self.racers[index].next;
        let Some(gate)=self.gate(t,next,s.laps)else{return key};
        if c.gear<1||c.act.spin>0||c.invuln>0.||c.flying()&&!c.act.hop||key.reset{return key}
        let d=gate.at-c.s;
        let u=t.road(c.s,c.lane).dir();
        let v=c.vel.dot(u);
        if v<11.||d<0.||d>v*1.93+28.{return key}
        let eta=d/v;
        let skill=s.difficulty as f32;
        let style=(c.style*3.19+next as f32*0.618+index as f32*0.271).fract();
        let reach=1.29+0.09*skill+0.13*style;
        if !gate.armed()||eta>reach+0.13{return key}
        // Leave room for a real attack or uppercut. Otherwise reserve
        // the button during the approach. Fuel and the next braking zone
        // affect whether it is worth chasing the jump lane.
        let danger=c.act.evade.target().is_some();
        let ready=c.energy>=COST+0.038;
        let hot=gate.side;
        let same=c.lane*hot>0.5;
        let cautious=t.approach(gate.at+v*0.68,hot*2.6)<v*0.87;
        let commit=c.act.hop&&same;
        let threshold=0.405+style*0.146-skill*0.043+if cautious{0.176}else{0.};
        let jump=!gate.broken&&(commit||ready&&(
            c.energy>=threshold&&style<0.614+skill*0.087||same&&eta<0.61
        ));
        let side=if jump{hot}else{-hot};
        if gate.broken&&same&&eta<0.77{return key}

        let width=(t.half*0.46).clamp(2.41,4.72);
        let aim=side*(width+(c.style-0.5)*1.86);
        let err=aim-c.lane;
        let across=c.vel.dot(u.perp());
        let grip=c.side_power(t,s.rain(),v)*if c.act.hop{0.83}else{1.};
        let bias=t.turn(c.s+v*0.095,c.lane)*v*v*if c.act.hop{0.49}else{0.874};
        let turn=((bias+err*16.5-across*3.73)/grip.max(8.)).clamp(-1.,1.);
        let weight=((reach-eta)/0.37).clamp(0.,1.)*if danger{0.51}else{1.};
        let weight=if c.act.drifting(){weight*0.32}else{weight};
        key.turn+=(turn-key.turn)*weight;
        if !key.ai&&!key.analog{
            key.turn=if key.turn.abs()>0.436{key.turn.signum()}else{0.};
        }
        if !danger&&!c.flying()&&eta<1.28{
            if jump{
                // Jump windows are broad. A poorly lined-up approach can
                // still hit the wall or miss a bonus on the other half.
                let fire=0.566+(style-0.43)*(0.29-skill*0.043);
                key.slide=c.can_jump()&&eta<fire&&eta>0.102&&c.lane*hot> -0.28;
                key.boost=false;
                if key.slide{key.stop=0.;key.gas=1.;}
            }else if eta<0.98{key.slide=false;}
        }
        if commit&&eta<0.54&&c.arc.height<1.87{key.stop=0.;}
        key
    }
}
