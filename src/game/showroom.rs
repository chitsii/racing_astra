use super::*;

#[derive(Clone,Copy)]
pub struct Bench{
    pub model:usize,pub rpm:f32,pub gas:f32,pub pop:f32,pub visible:f32,
    pub twist:f32,vel:f32,cooldown:f32,
}
impl Default for Bench{
    fn default()->Self{
        Self{model:0,rpm:970.,gas:0.,pop:0.,visible:0.,twist:0.,vel:0.,cooldown:0.}
    }
}
impl Game{
    pub fn inspecting(&self)->bool{matches!(self.screen,Screen::Garage|Screen::Design)&&!self.in_race}
    pub fn on_stand(&self)->bool{self.inspecting()||self.screen==Screen::Tune&&!self.in_race}
    pub fn rev(&mut self,dt:f32,gas:f32){
        let model=self.profile.setup.players[0].model;
        let bench=&mut self.bench;
        if bench.model!=model{*bench=Bench{model,..Default::default()};}
        let spec=crate::car::SPECS[model];
        let idle=if model==2{864.}else{979.};
        let target=idle+gas*(spec.redline-idle);
        let old=bench.gas;
        bench.gas+=(gas-bench.gas)*(1.-(-dt*22.).exp());
        bench.pop=(bench.pop-dt).max(0.);
        bench.cooldown=(bench.cooldown-dt).max(0.);
        if bench.rpm>0.64*spec.redline&&gas<0.22&&old>0.38&&bench.gas<=0.38{
            bench.pop=0.124;bench.cooldown=0.39;
        }
        bench.visible=if gas>0.01{2.}else{(bench.visible-dt).max(0.)};
        let response=if target>=bench.rpm{[2.89,2.47,2.19,3.42,4.24,2.71][model]}else{2.11};
        let before=bench.rpm;
        bench.rpm+=(target-bench.rpm)*(1.-(-dt*response).exp());
        if bench.rpm>=spec.redline*0.987&&gas>0.92&&bench.cooldown==0.{
            bench.rpm-=135.;bench.pop=0.079;bench.cooldown=0.226;
        }
        // Damped chassis reaction to angular acceleration of the crank.
        bench.vel+=0.0000083*(bench.rpm-before);
        let steps=(dt*140.).ceil().max(1.);
        for _ in 0..steps as u32{
            let h=dt/steps;
            bench.vel-=(bench.vel*8.2+bench.twist*162.)*h;
            bench.twist+=bench.vel*h;
        }
    }
}
