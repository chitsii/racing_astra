use super::*;
impl Canvas{
    pub(super) fn bindings(&mut self,g:&Game){
        let m=self.margin();let y=(self.h-1080.)*0.5;
        self.rect(0.,0.,self.w,self.h,a(INK,0.884));
        self.text(Speed,"INPUT",m,y+121.,99.,LIGHT,0.,1.);
        self.text(Jp,"操作の割り当て",m+227.,y+140.,24.,SILVER,0.,0.47);
        let tab=g.bindings.page;
        for (i,v) in ["キーボード","ゲームパッド","入力調整"].into_iter().enumerate(){
            let x=self.w-m-634.+i as f32*217.;
            let col=if tab==i{LIGHT}else{GREY};
            self.text(Jp,v,x+98.,y+128.,23.,col,0.5,1.);
            self.skew(x,y+165.,194.,5.,1.,if tab==i{FIRE}else{a(GREY,0.3)});
        }
        let rows=g.rows();
        let n=[10,7,8][tab];
        let h=[63.,78.,75.][tab];
        let w=((self.w-2.*m)*0.5-37.).min(949.);
        if tab==2{
            let x=self.w*0.5+63.;let l=self.w-m-x;
            self.skew(x-16.,y+248.,l,577.,4.,a(PANEL,0.766));
            self.text(Bold,"INPUT MONITOR",x+29.,y+307.,23.,MINT,0.,2.);
            for j in 0..3{
                let v=g.bindings.live[j];let cy=y+387.+121.*j as f32;
                let start=x+27.;let bar=l-90.;
                let mut left=start;let mut right=start+bar*v;
                self.text(Bold,["STEERING","THROTTLE","BRAKE"][j],start,cy,23.,LIGHT,0.,1.);
                self.text(Bold,&format!("{:0.0} %",v*100.),start+bar,cy,24.,LIGHT,1.,1.);
                self.skew(start,cy+30.,bar,16.,2.,a(GREY,0.22));
                if j==0{
                    left+=bar*0.5;right=left+bar*v*0.5;
                    self.skew(left,cy+27.,2.,22.,2.,LIGHT);
                }
                if v.abs()>0.001{self.skew(left.min(right),cy+30.,(left-right).abs(),16.,1.5,[ICE,MINT,FIRE][j]);}
            }
            self.text(Jp,"トリガーと左スティックの動作を確認できます。",x+27.,y+775.,20.,SILVER,0.,0.);
        }
        for (i,r) in rows.iter().enumerate(){
            let x=m+(i/n)as f32*(w+67.);
            self.row(g,r,i,[x,y+276.+(i%n)as f32*h,w,h-7.]);
        }
        let hint=[
            "変更する操作を選んで決定し、新しいキーを押します。矢印キーでも運転できます。",
            "決定して新しいボタンを押すか、左右で変更します。メニューの操作は共通です。",
            "ステア応答を小さくすると、スティックを少し倒したときの反応が強くなります。",
        ][tab];
        self.text(Jp,hint,m,y+923.,22.,LIGHT,0.,0.4);
        self.text(Jp,if tab==2{"アクセルを変更するとブレーキも入れ替わります。"}else{"使用中のキーやボタンを選ぶと、割り当てが入れ替わります。"},m,y+964.,20.,SILVER,0.,0.4);
        self.footer(g,&[("Q  E","LB  RB","ページ"),("ENTER","A","決定"),("ESC","B","戻る")]);
        if let Some(i)=g.bindings.waiting{
            self.rect(0.,0.,self.w,self.h,a(INK,0.78));
            let cx=self.w*0.5;let cy=self.h*0.5;
            self.skew(cx-416.,cy-156.,832.,312.,6.,PANEL);
            self.skew(cx-416.,cy-156.,832.,5.,1.,FIRE);
            self.text(Bold,if tab==0{"KEYBOARD"}else{"GAMEPAD"},cx,cy-104.,24.,MINT,0.5,2.);
            self.text(Jp,rows[i].name,cx,cy-33.,42.,LIGHT,0.5,1.);
            self.text(Jp,if tab==0{"割り当てるキーを押してください"}else{"割り当てるボタンを押してください"},cx,cy+41.,25.,SILVER,0.5,0.1);
            self.text(Jp,"ESC  /  MENU  でキャンセル",cx,cy+105.,21.,GREY,0.5,0.6);
        }
    }
}
