use super::*;
const GUIDE:[(&str,&str);8]=[
    ("コースに合わせた初期値を選びます。","調整内容はマシンごとに保存されます。"),
    ("比率を上げると低速からの加速を重視します。","各ギアで出せる最高速度は下がります。"),
    ("空力で高速コーナーのグリップを高めます。","同時に空気抵抗も大きくなります。"),
    ("F はフロントに割り当てる制動力の割合です。","前寄りで安定し、後ろ寄りで旋回しやすくなります。"),
    ("前後タイヤの横方向の応答を調整します。","左で直進安定性、右で回頭性を高めます。"),
    ("出力を上げると短時間の加速が強くなります。","エネルギーの消費も速くなります。"),
    ("このマシンの走行設定を初期値に戻します。","ボディカラーとデザインは維持されます。"),
    ("ガレージに戻ります。","保存した設定は対戦でも使用できます。"),
];
impl Canvas{
    pub(super) fn tuning(&mut self,g:&Game){
        let m=self.margin();
        let y=(self.h-1080.)*0.5;
        let choice=g.profile.setup.players[0];
        let t=choice.mods.tune;
        let spec=SPECS[choice.model];
        let x=self.w-m-842.;
        self.skew(x,y+162.,842.,768.,6.,a(INK,0.922));
        let l=x+43.;let r=x+797.;
        self.text(Speed,&spec.name.to_uppercase(),l,y+223.,52.,LIGHT,0.,1.);
        self.text(Bold,"GEAR  /  SPEED",r,y+231.,19.,SILVER,1.,2.);
        let left=l+56.;let dy=204.;let top=y+296.;
        let graph_w=r-left-12.;
        let point=|km:f32,rpm:f32|vec2(left+km/450.*graph_w,top+(1.-rpm)*dy);
        for k in 0..=9{
            let speed=k as f32*50.;
            let v=point(speed,0.);
            self.line(v,point(speed,1.),1.5,a(GREY,0.19));
            self.text(Bold,&(k*50).to_string(),v.x,v.y+24.,17.,GREY,0.5,0.45);
        }
        for k in 0..=4{
            let rpm=k as f32*0.25;let p=point(0.,rpm);
            self.line(p,point(450.,rpm),1.5,a(GREY,0.32));
            self.text(Book,&format!("{:0.0}",spec.redline*rpm),p.x-12.,p.y,17.,GREY,1.,0.);
        }
        self.text(Bold,"RPM",l,y+269.,16.,SILVER,0.,1.);
        self.text(Bold,"KM/H",r,y+552.,16.,SILVER,1.,1.);
        for (j,factor) in [1.,t.ratio()].into_iter().enumerate(){
            if j==0&&factor==1.{continue}
            let stock=factor==1.&&t.ratio()!=1.;
            let mut from=0.;
            for (i,to) in spec.gears.iter().enumerate(){
                let max=*to/factor;let p=point(from,from/max);let q=point(max,1.);
                if !stock{
                    self.quad([p,q,point(max,0.),point(from,0.)],[a(FIRE,0.089),a(FIRE,0.146),a(FIRE,0.012),a(FIRE,0.012)]);
                    self.line(q,point(max,0.),1.6,a(FIRE,0.39));
                    self.text(Bold,&(i+1).to_string(),q.x,q.y-22.,21.,LIGHT,0.5,0.);
                }
                self.line(p,q,if stock{2.}else{4.},if stock{a(SILVER,0.43)}else{FIRE});
                from=max;
            }
        }
        self.text(Jp,"走行テスト   /   ドライ・AT・ニトロなし",l,y+583.,20.,LIGHT,0.,0.45);
        self.text(Jp,"標準",r-225.,y+583.,20.,GREY,1.,0.5);
        self.text(Jp,"現在",r-92.,y+583.,20.,LIGHT,1.,0.5);
        let [b,v]=g.metrics;
        for (i,(label,unit,a0,b0,benefit,prec)) in [
            ("0 - 100 km/h","s",b.sprint,v.sprint,-1.,2),
            ("0 - 1/4 mile","s",b.quarter,v.quarter,-1.,2),
            ("1 km 地点の速度","km/h",b.terminal,v.terminal,1.,1),
            ("100 - 0 km/h","m",b.stop,v.stop,-1.,1),
            ("限界横 G  /  200 km/h","G",b.lateral,v.lateral,1.,2),
            ("ニトロ持続時間  /  100 %","s",crate::car::tune::Tune::default().duration(),t.duration(),1.,2),
        ].into_iter().enumerate(){
            let cy=y+629.+i as f32*49.;
            self.rect(l,cy-24.,r-l,1.5,a(GREY,0.22));
            self.text(if label.is_ascii(){Bold}else{Jp},label,l,cy,if label.is_ascii(){24.}else{21.},SILVER,0.,0.3);
            let old=format!("{a0:.prec$}");let value=format!("{b0:.prec$}");
            self.text(Book,&old,r-225.,cy,23.,GREY,1.,0.4);
            let col=if old==value{LIGHT}else if (b0-a0)*benefit>0.{MINT}else{SUN};
            self.text(Bold,&value,r-92.,cy,26.,col,1.,0.4);
            self.text(Bold,unit,r-72.,cy,18.,GREY,0.,0.7);
        }
        for (i,v) in t.values().into_iter().enumerate(){
            let w=80.;let fy=y+302.+69.*(i+1)as f32;let lx=m+214.+if g.selected==i+1{10.*ease(g.cursor_age/0.14)}else{0.};
            for j in -5..=5{
                let selected=v==j;
                let h=if selected{20.}else if j==0{14.}else{7.};
                let col=if selected{LIGHT}else{a(SILVER,0.46)};
                self.skew(lx+w*(5+j)as f32/11.,fy-h*0.5,if selected{8.}else{5.},h,1.5,col);
            }
        }
        let (a,b)=GUIDE[g.selected.min(7)];
        self.text(Jp,a,m+14.,y+878.,21.,LIGHT,0.,0.1);
        self.text(Jp,b,m+14.,y+916.,21.,SILVER,0.,0.1);
    }
}
