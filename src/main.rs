use macroquad::prelude::*;
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

const BG: Color = Color::from_rgba(0,0,0,255);
const PANEL: Color = Color::from_rgba(24,24,26,255);
const TEXT: Color = Color::from_rgba(245,245,247,255);
const MUTED: Color = Color::from_rgba(160,160,164,255);
const ACCENT: Color = Color::from_rgba(75,145,220,255);

#[derive(Clone, Copy, PartialEq)]
enum Page { Home, Recent, Images, Videos, Audio, Documents, Downloads, Apks, Internal, SdCard, OneDrive, GoogleDrive }
#[derive(Clone, Copy, PartialEq)]
enum Dialog { None, Rename, NewFolder, Delete }

fn label(p:Page)-> &'static str { match p {
 Page::Home=>"My Files",Page::Recent=>"Recent files",Page::Images=>"Images",Page::Videos=>"Videos",
 Page::Audio=>"Audio files",Page::Documents=>"Documents",Page::Downloads=>"Downloads",
 Page::Apks=>"Installation files",Page::Internal=>"Internal storage",Page::SdCard=>"SD card",
 Page::OneDrive=>"OneDrive",Page::GoogleDrive=>"Google Drive" } }
fn fname(p:&Path)->String { p.file_name().map(|v|v.to_string_lossy().into_owned()).unwrap_or_else(||p.display().to_string()) }
fn entries(path:&Path)->Vec<PathBuf>{
 let mut v:Vec<_>=fs::read_dir(path).map(|r|r.filter_map(|e|e.ok().map(|x|x.path())).collect()).unwrap_or_default();
 v.sort_by_key(|p|(p.is_file(),fname(p).to_lowercase())); v
}
fn ext(p:&Path)->String { p.extension().unwrap_or_default().to_string_lossy().to_lowercase() }
fn matches_page(p:&Path,page:Page)->bool {
 let e=ext(p);
 match page {
  Page::Images=>["jpg","jpeg","png","gif","webp","bmp","heic"].contains(&e.as_str()),
  Page::Videos=>["mp4","mkv","mov","webm","avi","3gp"].contains(&e.as_str()),
  Page::Audio=>["mp3","wav","m4a","aac","ogg","flac"].contains(&e.as_str()),
  Page::Documents=>["pdf","txt","doc","docx","xls","xlsx","ppt","pptx","csv"].contains(&e.as_str()),
  Page::Downloads=>p.starts_with("/storage/emulated/0/Download"),
  Page::Apks=>e=="apk", _=>true
 }
}
fn copy_item(src:&Path,dst:&Path)->std::io::Result<()> {
 if src.is_dir() {
  fs::create_dir_all(dst)?;
  for child in fs::read_dir(src)? { let child=child?; copy_item(&child.path(),&dst.join(child.file_name()))?; }
 } else { if let Some(parent)=dst.parent(){fs::create_dir_all(parent)?;} fs::copy(src,dst)?; }
 Ok(())
}
fn draw_icon(kind:usize,x:f32,y:f32,c:Color,s:f32){
 let cx=x+11.0*s;let cy=y+11.0*s;
 match kind {
  0=>{draw_circle_lines(cx,cy,9.0*s,1.8*s,c);draw_line(cx,cy,cx,cy-5.0*s,1.8*s,c);draw_line(cx,cy,cx+4.0*s,cy+2.0*s,1.8*s,c);}
  1=>{draw_rectangle_lines(x+2.0*s,y+3.0*s,18.0*s,16.0*s,1.8*s,c);draw_circle(cx-4.0*s,cy-3.0*s,2.0*s,c);draw_line(x+4.0*s,y+17.0*s,x+10.0*s,y+11.0*s,1.8*s,c);}
  2=>{draw_rectangle_lines(x+2.0*s,y+3.0*s,18.0*s,16.0*s,1.8*s,c);draw_triangle(vec2(x+9.0*s,y+7.0*s),vec2(x+9.0*s,y+16.0*s),vec2(x+16.0*s,y+11.5*s),c);}
  3=>{draw_line(x+5.0*s,y+4.0*s,x+5.0*s,y+16.0*s,2.0*s,c);draw_line(x+5.0*s,y+4.0*s,x+16.0*s,y+2.0*s,2.0*s,c);draw_circle(x+3.0*s,y+17.0*s,3.0*s,c);}
  4=>{draw_rectangle_lines(x+4.0*s,y+2.0*s,14.0*s,19.0*s,1.8*s,c);draw_line(x+7.0*s,y+9.0*s,x+15.0*s,y+9.0*s,1.2*s,c);}
  5=>{draw_line(cx,y+2.0*s,cx,y+17.0*s,1.8*s,c);draw_line(x+6.0*s,y+11.0*s,cx,y+17.0*s,1.8*s,c);draw_line(x+3.0*s,y+20.0*s,x+19.0*s,y+20.0*s,1.8*s,c);}
  6=>draw_text("APK",x,y+16.0*s,12.0*s,c),
  7=>{draw_rectangle_lines(x+5.0*s,y+1.0*s,13.0*s,21.0*s,1.6*s,c);}
  8=>{draw_rectangle_lines(x+3.0*s,y+3.0*s,17.0*s,17.0*s,1.6*s,c);}
  _=>{draw_circle(cx,cy,8.0*s,c);}
 }
}
fn button(text:&str,x:f32,y:f32,w:f32,s:f32,enabled:bool)->bool{
 let (mx,my)=mouse_position();let hit=mx>=x&&mx<=x+w&&my>=y&&my<=y+37.0*s;
 draw_rectangle(x,y,w,37.0*s,if hit&&enabled{Color::from_rgba(65,65,70,255)}else{Color::from_rgba(37,37,40,255)});
 draw_text(text,x+11.0*s,y+24.0*s,16.0*s,if enabled{TEXT}else{Color::from_rgba(90,90,94,255)});
 hit&&enabled&&is_mouse_button_pressed(MouseButton::Left)
}
fn draw_side(title:&str,sub:Option<&str>,y:f32,icon:usize,c:Color,s:f32,w:f32,selected:bool)->bool{
 let h=if sub.is_some(){68.0*s}else{61.0*s};let(mx,my)=mouse_position();
 if selected{draw_rectangle(8.0*s,y,w-16.0*s,h,Color::from_rgba(53,53,57,255));}
 draw_icon(icon,28.0*s,y+17.0*s,c,s);draw_text(title,77.0*s,y+31.0*s,23.0*s,TEXT);
 if let Some(t)=sub{draw_text(t,77.0*s,y+54.0*s,16.0*s,MUTED);}
 mx<w&&my>=y&&my<y+h&&is_mouse_button_pressed(MouseButton::Left)
}

#[macroquad::main("My Files")]
async fn main(){
 let mut page=Page::Home;let mut current=PathBuf::from("/storage/emulated/0");
 let mut selected:Option<PathBuf>=None;let mut clipboard:Option<(PathBuf,bool)>=None;
 let mut dialog=Dialog::None;let mut input=String::new();let mut status=String::new();
 let mut sidebar=true;let mut search_open=false;let mut search=String::new();let mut scroll=0.0f32;
 let mut last_tap=0.0f64;let mut last_path=PathBuf::new();
 loop{
  let sw=screen_width();let sh=screen_height();let s=(sw/1536.0).clamp(0.62,1.0);let side=(sw*0.265).clamp(285.0,408.0);
  clear_background(BG);
  if sidebar{
   draw_rectangle(0.0,0.0,side,sh,PANEL);draw_circle(side-18.0*s,18.0*s,18.0*s,PANEL);draw_circle(side-18.0*s,sh-18.0*s,18.0*s,PANEL);draw_rectangle(side-18.0*s,18.0*s,18.0*s,(sh-36.0*s).max(0.0),PANEL);
   for i in 0..3{draw_line(34.0*s,(78.0+i as f32*7.0)*s,52.0*s,(78.0+i as f32*7.0)*s,1.8*s,TEXT);}
   let mut y=130.0*s;
   let items=[(Page::Recent,"Recent files",0,Color::from_rgba(195,195,199,255)),(Page::Images,"Images",1,Color::from_rgba(218,93,139,255)),(Page::Videos,"Videos",2,Color::from_rgba(151,76,218,255)),(Page::Audio,"Audio files",3,Color::from_rgba(128,112,222,255)),(Page::Documents,"Documents",4,Color::from_rgba(220,174,91,255)),(Page::Downloads,"Downloads",5,Color::from_rgba(92,190,170,255)),(Page::Apks,"Installation files",6,Color::from_rgba(137,205,51,255))];
   for (p,t,i,c) in items{if draw_side(t,None,y,i,c,s,side,page==p){page=p;selected=None;scroll=0.0;}y+=61.0*s;if p==Page::Recent||p==Page::Apks{draw_line(22.0*s,y,side-17.0*s,y,1.0*s,Color::from_rgba(105,105,110,255));y+=13.0*s;}}
   if draw_side("Internal storage",Some("Browse device files"),y,7,MUTED,s,side,page==Page::Internal){page=Page::Internal;current=PathBuf::from("/storage/emulated/0");selected=None;scroll=0.0;}y+=72.0*s;
   if draw_side("SD card",Some("Check device"),y,8,MUTED,s,side,page==Page::SdCard){page=Page::SdCard;}y+=72.0*s;
   if draw_side("OneDrive",Some("Cloud connection not set up"),y,9,ACCENT,s,side,page==Page::OneDrive){page=Page::OneDrive;}y+=72.0*s;
   let _=draw_side("Google Drive",Some("Cloud connection not set up"),y,9,ACCENT,s,side,page==Page::GoogleDrive);
  }
  let mx0=if sidebar{side+1.0*s}else{0.0};let mw=sw-mx0;
  draw_text(label(page),mx0+47.0*s,97.0*s,29.0*s,TEXT);
  let (mx,my)=mouse_position();
  let bx=mx0+mw-100.0*s;draw_rectangle_lines(bx,77.0*s,18.0*s,19.0*s,1.7*s,TEXT);draw_line(bx+9.0*s,78.0*s,bx+9.0*s,95.0*s,1.3*s,TEXT);
  let sx=mx0+mw-43.0*s;draw_circle_lines(sx,86.0*s,8.0*s,1.8*s,TEXT);draw_line(sx+6.0*s,92.0*s,sx+13.0*s,99.0*s,1.8*s,TEXT);
  if is_mouse_button_pressed(MouseButton::Left)&&my<112.0*s{if mx>mx0+mw-62.0*s{search_open=!search_open;search.clear();}else if mx>mx0+mw-118.0*s{sidebar=!sidebar;}}
  if page==Page::Home{let h="Select an item from the list on the left.";let tw=measure_text(h,None,23.0*s,1.0).width;draw_text(h,mx0+(mw-tw)/2.0,sh*0.545,23.0*s,Color::from_rgba(205,205,208,255));}
  else if page==Page::SdCard||page==Page::OneDrive||page==Page::GoogleDrive{
   let m=if page==Page::SdCard{"SD card access depends on connected hardware"}else{"Cloud sign-in and sync are not implemented yet"};draw_text(m,mx0+45.0*s,sh*0.53,19.0*s,MUTED);
  }else{
   let mut all=if page==Page::Recent{let mut v=Vec::new();for p in [PathBuf::from("/storage/emulated/0/Download"),PathBuf::from("/storage/emulated/0/DCIM"),PathBuf::from("/storage/emulated/0/Documents"),PathBuf::from("/storage/emulated/0/Pictures")] {v.extend(entries(&p));}v.sort_by_key(|p|fs::metadata(p).and_then(|m|m.modified()).unwrap_or(SystemTime::UNIX_EPOCH));v.reverse();v}else{entries(&current)};
   all.retain(|p|matches_page(p,page)&&fname(p).to_lowercase().contains(&search.to_lowercase()));
   let mut y=121.0*s;
   if search_open{
    draw_rectangle(mx0+35.0*s,y,mw-70.0*s,42.0*s,Color::from_rgba(34,34,37,255));
    draw_text(&format!("Search: {}_",search),mx0+49.0*s,y+27.0*s,17.0*s,TEXT);
    if let Some(c)=get_char_pressed(){if !c.is_control(){search.push(c);}}
    if is_key_pressed(KeyCode::Backspace){search.pop();}
    if is_key_pressed(KeyCode::Enter){search_open=false;}
    y+=53.0*s;
   }
   let has=selected.is_some();
   let actions=[("Rename",75.0),("Delete",72.0),("Copy",65.0),("Cut",55.0),("Paste",65.0),("New folder",105.0)];
   let mut ax=mx0+35.0*s;
   for (a,w) in actions{
    let enabled=match a{"Rename"|"Delete"|"Copy"|"Cut"=>has,"Paste"=>clipboard.is_some(),_=>true};
    if button(a,ax,y,w*s,s,enabled){
     match a{
      "Rename"=>{input=selected.as_ref().map(|p|fname(p)).unwrap_or_default();dialog=Dialog::Rename;}
      "Delete"=>dialog=Dialog::Delete,
      "Copy"|"Cut"=>{if let Some(p)=selected.clone(){clipboard=Some((p,a=="Cut"));status=format!("{} ready",a);}},
      "Paste"=>{if let Some((src,cut))=clipboard.clone(){let dest=current.join(fname(&src));let result=if cut{fs::rename(&src,&dest)}else{copy_item(&src,&dest).map(|_|())};status=match result{Ok(_)=>{clipboard=None;format!("Pasted {}",fname(&dest))},Err(e)=>format!("Paste failed: {}",e)};}},
      "New folder"=>{input.clear();dialog=Dialog::NewFolder;},
      _=>{}
     }
    }ax+=(w+7.0)*s;
   }
   y+=49.0*s;
   if page==Page::Internal{draw_text(&format!(" / {}",current.display()),mx0+35.0*s,y+17.0*s,15.0*s,MUTED);y+=24.0*s;}
   let top=y;let rowh=54.0*s;let avail=(sh-top-12.0*s).max(0.0);let maxscroll=(all.len() as f32*rowh-avail).max(0.0);
   let (_,wy)=mouse_wheel();if wy!=0.0{scroll=(scroll-wy*30.0*s).clamp(0.0,maxscroll);}
   for (i,p) in all.iter().enumerate(){let ry=top+i as f32*rowh-scroll;if ry<top-rowh||ry>sh{continue;}
    let isdir=p.is_dir();let chosen=selected.as_ref()==Some(p);
    if chosen{draw_rectangle(mx0+20.0*s,ry,mw-40.0*s,rowh,Color::from_rgba(48,57,68,255));}
    let ic=if isdir{Color::from_rgba(222,174,53,255)}else{Color::from_rgba(155,155,160,255)};
    draw_rectangle(mx0+38.0*s,ry+16.0*s,25.0*s,20.0*s,ic);draw_text(&fname(p),mx0+82.0*s,ry+32.0*s,18.0*s,TEXT);
    if let Ok(md)=fs::metadata(p){let detail=if isdir{"Folder".to_string()}else{format!("{} bytes",md.len())};draw_text(&detail,mx0+82.0*s,ry+48.0*s,12.0*s,MUTED);}
    draw_line(mx0+82.0*s,ry+rowh,sw-20.0*s,ry+rowh,0.6*s,Color::from_rgba(52,52,55,255));
    if is_mouse_button_pressed(MouseButton::Left)&&mx>mx0&&my>=ry&&my<ry+rowh{
     if selected.as_ref()==Some(p)&&get_time()-last_tap<0.45&&last_path.as_path()==p.as_path()&&isdir{current=p.clone();page=Page::Internal;selected=None;scroll=0.0;}
     else{selected=Some(p.clone());last_tap=get_time();last_path=p.clone();}
    }
   }
   if all.is_empty(){draw_text(if current.exists(){"No matching files"}else{"Storage unavailable"},mx0+35.0*s,top+40.0*s,20.0*s,MUTED);}
   if is_key_pressed(KeyCode::Escape){if search_open{search_open=false;}else if let Some(parent)=current.parent(){current=parent.to_path_buf();page=Page::Internal;selected=None;scroll=0.0;}else{page=Page::Home;}}
  }
  if !status.is_empty(){draw_text(&status,if sidebar{side+35.0*s}else{35.0*s},sh-22.0*s,15.0*s,ACCENT);}
  if dialog!=Dialog::None{
   draw_rectangle(0.0,0.0,sw,sh,Color::from_rgba(0,0,0,175));
   let dw=(sw*0.62).min(520.0*s);let dx=(sw-dw)/2.0;let dy=sh*0.36;
   draw_rectangle(dx,dy,dw,190.0*s,Color::from_rgba(38,38,41,255));
   let title=match dialog{Dialog::Rename=>"Rename item",Dialog::NewFolder=>"Create folder",Dialog::Delete=>"Delete item?",Dialog::None=>""};
   draw_text(title,dx+24.0*s,dy+36.0*s,22.0*s,TEXT);
   if dialog==Dialog::Delete{draw_text(&format!("Delete {} permanently?",selected.as_ref().map(|p|fname(p)).unwrap_or_default()),dx+24.0*s,dy+77.0*s,16.0*s,MUTED);}
   else{
    draw_rectangle(dx+22.0*s,dy+55.0*s,dw-44.0*s,43.0*s,Color::from_rgba(20,20,22,255));
    draw_text(&format!("{}_",input),dx+32.0*s,dy+83.0*s,17.0*s,TEXT);
    if let Some(c)=get_char_pressed(){if !c.is_control(){input.push(c);}}
    if is_key_pressed(KeyCode::Backspace){input.pop();}
   }
   let yes=button(if dialog==Dialog::Delete{"Delete"}else{"Save"},dx+dw-190.0*s,dy+125.0*s,75.0*s,s,true);
   let no=button("Cancel",dx+dw-100.0*s,dy+125.0*s,80.0*s,s,true);
   if yes{
    match dialog{
     Dialog::Rename=>if let Some(src)=selected.clone(){if !input.trim().is_empty(){let dst=src.with_file_name(input.trim());status=match fs::rename(&src,&dst){Ok(_)=>{selected=Some(dst);"Renamed".into()},Err(e)=>format!("Rename failed: {}",e)};}},
     Dialog::NewFolder=>if !input.trim().is_empty(){status=match fs::create_dir(current.join(input.trim())){Ok(_)=>"Folder created".into(),Err(e)=>format!("Create failed: {}",e)};},
     Dialog::Delete=>if let Some(src)=selected.clone(){let r=if src.is_dir(){fs::remove_dir_all(&src)}else{fs::remove_file(&src)};status=match r{Ok(_)=>{selected=None;"Deleted".into()},Err(e)=>format!("Delete failed: {}",e)};},
     Dialog::None=>{}
    }dialog=Dialog::None;
   }
   if no||is_key_pressed(KeyCode::Escape){dialog=Dialog::None;}
  }
  next_frame().await;
 }
}
