//! The same Space press can be a launch, an escape or a counter. Compare
//! the two moving hulls in the track frame so the rules survive inversions.
use super::*;

pub(crate) fn vertical(t:&Track,a:&mut Car,b:&mut Car)->bool{
    if a.out_tick!=0||b.out_tick!=0||a.invuln>0.||b.invuln>0.{return false;}
    if a.act.spin>0||b.act.spin>0{return false;}
    if !(a.act.hop||b.act.hop)||a.act.guard>0||b.act.guard>0{return false;}
    let along=t.delta(a.s,b.s);
    if along.abs()>6.1||(a.lane-b.lane).abs()>3.3||t.apart(a.s,a.lane,b.s,b.lane){return false;}
    let (high,low)=if a.road_height(t)>b.road_height(t){(a,b)}else{(b,a)};
    // Automatic gap crossings have their own landing corridor. Neither
    // combatant can be knocked off the flight spline by a manually jumping car.
    if high.flying()&&!high.act.hop||low.flying()&&!low.act.hop{return false;}
    let (hla,hwa)=high.dimensions(t);
    let (lla,lwa)=low.dimensions(t);
    let (dx,dz)=(along.abs()/(hla+lla+0.21),(high.lane-low.lane).abs()/(hwa+lwa+0.18));
    if dx>=1.||dz>=1.||dx*dx+dz*dz>1.56{return false;}
    let delta=high.road_height(t)-low.road_height(t);
    if delta>1.52{return false;}
    let dv=low.arc.vz-high.arc.vz;
    if dv<1.||high.arc.height<0.29{return false;}
    let counter=low.rising()&&high.act.hop&&high.arc.airborne>low.arc.airborne+0.073;
    let stomp=high.act.hop&&high.arc.vz< -1.4;
    if !counter&&!stomp{return false;}
    let (attacker,victim)=if counter{(low,high)}else{(high,low)};
    let point=(attacker.pos(t)+victim.pos(t))*0.5;
    for c in [&mut *attacker,&mut *victim]{
        c.touch=point;c.rail=false;
        c.scrape=1.;c.contact_age=0.;c.hits=c.hits.saturating_add(1);
        c.act.flash=137;
    }
    victim.act.evade.interrupt();
    victim.impact=1.;
    victim.act.clash=if counter{Clash::Launched}else{Clash::Crushed};
    victim.act.taken=victim.act.taken.saturating_add(1);
    victim.act.combo=0;victim.act.spin=SPIN;victim.act.guard=GUARD;
    victim.act.arm=0;victim.act.slide=0;victim.act.exit=0;victim.act.queued=0;
    victim.drift.cancel();victim.drift.release=0.;
    victim.arc.pad=0.;victim.arc.tap=0.;victim.arc.slingshot=0.;
    victim.launch=0.;victim.boost=0.;victim.arc.overdrive=false;
    // Keep continuous position and speed on both machines. The spin is
    // presented around the car's centre and never spins the chase camera.
    let resistance=((victim.spec().mass-1130.)/380.).clamp(0.,1.);
    let forward=t.road(victim.s,victim.lane).dir();
    let across=forward.perp();
    let ahead=victim.vel.dot(forward);
    let loss=(ahead.abs()*(0.235-0.077*resistance)+2.45).min(22.2);
    let lateral=victim.vel.dot(across)*0.31+(victim.lane-attacker.lane).clamp(-1.,1.)*2.6;
    victim.vel=forward*(ahead.signum()*(ahead.abs()-loss).max(0.))+across*lateral;
    victim.omega=0.;
    if counter{
        // The victim tumbles, but always has a clean and rapid landing.
        let h=victim.arc.height;
        victim.start_hop((6.3*(1.-h/3.35)).clamp(1.65,6.3));
        victim.arc.height=h;
        attacker.act.uppers=attacker.act.uppers.saturating_add(1);
        attacker.act.clash=Clash::Upper;
    }else{
        if victim.act.hop{victim.arc.vz=victim.arc.vz.min(-6.);}
        attacker.act.stomps=attacker.act.stomps.saturating_add(1);
        attacker.act.clash=Clash::Stomp;
        let h=attacker.arc.height;
        let arm=attacker.act.arm;
        attacker.start_hop((2.*GRAVITY*(3.-h)).max(9.).sqrt().min(10.9));
        attacker.arc.height=h;
        attacker.act.arm=arm;
    }
    attacker.act.combo=attacker.act.combo.saturating_add(1);
    attacker.arc.tap=0.35;
    attacker.arc.pad=attacker.arc.pad.max(0.79);
    attacker.energy=(attacker.energy+0.116).min(1.);
    let axis=t.road(attacker.s,attacker.lane).dir();
    if attacker.vel.dot(axis)>0.{attacker.vel+=axis*(5.1*(1.-attacker.speed()/213.).clamp(0.,1.));}
    attacker.impact=attacker.impact.max(0.29);
    true
}
