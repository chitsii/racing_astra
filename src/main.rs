#![cfg_attr(all(windows,not(debug_assertions)),windows_subsystem="windows")]
mod camera;
mod audio;
mod car;
mod challenge;
mod controls;
mod game;
mod gpu;
mod link;
mod mesh;
mod params;
mod probe;
mod profile;
mod race;
mod rollback;
mod track;
mod ui;
mod wave;
mod window;
mod world;

fn report(problem:&str){
    let message=format!("ASTRA を起動・実行できませんでした。\nゲームのフォルダーとグラフィックスドライバーをご確認ください。\n\n{problem}");
    let _=profile::atomic_save(&profile::folder().join("last-error.txt"),message.as_bytes());
    eprintln!("{message}");
    #[cfg(windows)]
    if std::env::args_os().len()==1{
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW,MB_ICONERROR};
        let wide=|s:&str|s.encode_utf16().chain([0]).collect::<Vec<_>>();
        unsafe{MessageBoxW(std::ptr::null_mut(),wide(&message).as_ptr(),wide("ASTRA").as_ptr(),MB_ICONERROR);}
    }
}
fn launch()->gpu::Result<()>{
    let exe=std::env::current_exe()?;
    let base=exe.parent().ok_or("executable path")?;
    if base.join("assets").is_dir()||base.join("shaders").is_dir(){std::env::set_current_dir(base)?;}
    else if base.ends_with("target/release")||base.ends_with("target/debug"){
        std::env::set_current_dir(base.join("../.."))?;
    }
    if !std::path::Path::new("assets/vela.car").is_file()||!std::path::Path::new("shaders/common.wgsl").is_file(){
        return Err("assets と shaders を ASTRA.exe と同じフォルダーに置いてください。".into());
    }
    let args:Vec<String>=std::env::args().skip(1).collect();
    match args.first().map(String::as_str){
        Some("render")=>probe::run(&args[1..]),
        Some("show")=>probe::show(&args[1..]),
        Some("mix")=>probe::mix(),
        Some("music-index")=>audio::build_index(),
        Some("verify-peer")=>probe::peer(&args[1..]),
        _=>window::run(&args),
    }
}
fn main(){
    std::panic::set_hook(Box::new(|info|{
        if std::thread::current().name()==Some("main"){report(&info.to_string());}
        else{eprintln!("{info}");}
    }));
    if let Err(error)=launch(){report(&error.to_string());std::process::exit(1);}
}
