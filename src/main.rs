use macroquad::prelude::*;
use std::path::{Path, PathBuf};

const BG: Color = Color::from_rgba(0, 0, 0, 255);
const PANEL: Color = Color::from_rgba(24, 24, 26, 255);
const TEXT: Color = Color::from_rgba(245, 245, 247, 255);
const MUTED: Color = Color::from_rgba(160, 160, 164, 255);
const LINE: Color = Color::from_rgba(105, 105, 110, 255);

#[derive(Clone, Copy, PartialEq)]
enum Page { Home, Recent, Images, Videos, Audio, Documents, Downloads, Apks, Internal, SdCard, OneDrive, GoogleDrive }

fn list_directory(path: &Path) -> Vec<PathBuf> {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
        .map(|items| items.filter_map(|item| item.ok().map(|e| e.path())).collect())
        .unwrap_or_default();
    entries.sort_by_key(|p| (p.is_file(), p.file_name().unwrap_or_default().to_string_lossy().to_lowercase()));
    entries
}

fn name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned())
        .filter(|n| !n.is_empty()).unwrap_or_else(|| path.display().to_string())
}

fn label(page: Page) -> &'static str {
    match page {
        Page::Home => "My Files", Page::Recent => "Recent files", Page::Images => "Images",
        Page::Videos => "Videos", Page::Audio => "Audio files", Page::Documents => "Documents",
        Page::Downloads => "Downloads", Page::Apks => "Installation files", Page::Internal => "Internal storage",
        Page::SdCard => "SD card", Page::OneDrive => "OneDrive", Page::GoogleDrive => "Google Drive",
    }
}

fn draw_icon(kind: usize, x: f32, y: f32, color: Color, s: f32) {
    let cx = x + 11.0*s;
    let cy = y + 11.0*s;
    match kind {
        0 => { // recent / clock
            draw_circle_lines(cx, cy, 9.0*s, 1.8*s, color);
            draw_line(cx, cy, cx, cy-5.0*s, 1.8*s, color);
            draw_line(cx, cy, cx+4.0*s, cy+2.0*s, 1.8*s, color);
        },
        1 => { // image
            draw_rectangle_lines(x+2.0*s,y+3.0*s,18.0*s,16.0*s,1.8*s,color);
            draw_circle(cx-4.0*s,cy-3.0*s,2.0*s,color);
            draw_line(x+4.0*s,y+17.0*s,x+10.0*s,y+11.0*s,1.8*s,color);
            draw_line(x+10.0*s,y+11.0*s,x+15.0*s,y+16.0*s,1.8*s,color);
        },
        2 => { // video
            draw_rectangle_lines(x+2.0*s,y+3.0*s,18.0*s,16.0*s,1.8*s,color);
            draw_triangle(vec2(x+9.0*s,y+7.0*s),vec2(x+9.0*s,y+16.0*s),vec2(x+16.0*s,y+11.5*s),color);
        },
        3 => { // audio
            draw_line(x+5.0*s,y+4.0*s,x+5.0*s,y+16.0*s,2.0*s,color);
            draw_line(x+5.0*s,y+4.0*s,x+16.0*s,y+2.0*s,2.0*s,color);
            draw_line(x+16.0*s,y+2.0*s,x+16.0*s,y+13.0*s,2.0*s,color);
            draw_circle(x+3.0*s,y+17.0*s,3.0*s,color);
            draw_circle(x+14.0*s,y+14.0*s,3.0*s,color);
        },
        4 => { // document
            draw_rectangle_lines(x+4.0*s,y+2.0*s,14.0*s,19.0*s,1.8*s,color);
            draw_line(x+7.0*s,y+9.0*s,x+15.0*s,y+9.0*s,1.2*s,color);
            draw_line(x+7.0*s,y+13.0*s,x+15.0*s,y+13.0*s,1.2*s,color);
        },
        5 => { // download
            draw_line(cx, y+2.0*s, cx, y+15.0*s, 1.8*s, color);
            draw_line(x+6.0*s,y+11.0*s,cx,y+17.0*s,1.8*s,color);
            draw_line(x+16.0*s,y+11.0*s,cx,y+17.0*s,1.8*s,color);
            draw_line(x+3.0*s,y+20.0*s,x+19.0*s,y+20.0*s,1.8*s,color);
        },
        6 => { draw_text("APK",x,y+16.0*s,12.0*s,color); },
        7 => { // phone
            draw_rectangle_lines(x+5.0*s,y+1.0*s,13.0*s,21.0*s,1.6*s,color);
            draw_circle(cx,y+19.0*s,0.8*s,color);
        },
        8 => { // sd
            draw_rectangle_lines(x+3.0*s,y+3.0*s,17.0*s,17.0*s,1.6*s,color);
            for i in 0..3 { draw_line(x+(7.0+i as f32*4.0)*s,y+3.0*s,x+(7.0+i as f32*4.0)*s,y+9.0*s,1.3*s,color); }
        },
        9 => { // cloud
            draw_circle(x+8.0*s,y+12.0*s,6.0*s,color);
            draw_circle(x+14.0*s,y+9.0*s,7.0*s,color);
            draw_circle(x+18.0*s,y+14.0*s,5.0*s,color);
            draw_rectangle(x+6.0*s,y+11.0*s,13.0*s,7.0*s,color);
        },
        _ => {
            draw_circle(cx,cy,9.0*s,color);
            draw_line(cx-5.0*s,cy,cx+5.0*s,cy,1.5*s,BG);
            draw_line(cx,cy-5.0*s,cx,cy+5.0*s,1.5*s,BG);
        }
    }
}

fn draw_sidebar_item(page: Page, current: Page, y: f32, icon: usize, color: Color, title: &str, subtitle: Option<&str>, scale: f32, width: f32) -> bool {
    let h = if subtitle.is_some() { 68.0*scale } else { 61.0*scale };
    if current == page {
        draw_rectangle(8.0*scale,y,width-16.0*scale,h,Color::from_rgba(53,53,57,255));
    }
    draw_icon(icon,28.0*scale,y+17.0*scale,color,scale);
    draw_text(title,77.0*scale,y+31.0*scale,23.0*scale,TEXT);
    if let Some(sub) = subtitle { draw_text(sub,77.0*scale,y+54.0*scale,16.0*scale,MUTED); }
    let (mx,my)=mouse_position();
    is_mouse_button_pressed(MouseButton::Left) && mx < width && my >= y && my < y+h
}

#[macroquad::main("My Files")]
async fn main() {
    let mut page = Page::Home;
    let mut current = PathBuf::from("/storage/emulated/0");
    let mut entries: Vec<PathBuf> = Vec::new();
    let mut scroll = 0.0_f32;
    let mut sidebar_open = true;
    let mut search_open = false;
    let mut search = String::new();
    let mut show_settings = false;

    loop {
        let sw=screen_width(); let sh=screen_height();
        let scale=(sw/1536.0).clamp(0.62,1.0);
        let side=(sw*0.265).clamp(285.0,408.0);
        clear_background(BG);

        // Sidebar: Samsung My Files tablet layout
        if sidebar_open {
            draw_rectangle(0.0,0.0,side,sh,PANEL);
            draw_circle(side-18.0*scale,18.0*scale,18.0*scale,PANEL);
            draw_circle(side-18.0*scale,sh-18.0*scale,18.0*scale,PANEL);
            // square off the rounded edge except at the far corners
            draw_rectangle(side-18.0*scale,18.0*scale,18.0*scale,(sh-36.0*scale).max(0.0),PANEL);

            // hamburger
            for i in 0..3 { draw_line(34.0*scale,(78.0+i as f32*7.0)*scale,52.0*scale,(78.0+i as f32*7.0)*scale,1.8*scale,TEXT); }
            // settings gear approximation
            let gx=side-36.0*scale; let gy=87.0*scale;
            draw_circle_lines(gx,gy,9.0*scale,1.8*scale,MUTED);
            draw_circle_lines(gx,gy,3.0*scale,1.5*scale,MUTED);

            let mut y=130.0*scale;
            let rows=[
                (Page::Recent,0,Color::from_rgba(195,195,199,255),"Recent files",None),
                (Page::Images,1,Color::from_rgba(218,93,139,255),"Images",None),
                (Page::Videos,2,Color::from_rgba(151,76,218,255),"Videos",None),
                (Page::Audio,3,Color::from_rgba(128,112,222,255),"Audio files",None),
                (Page::Documents,4,Color::from_rgba(220,174,91,255),"Documents",None),
                (Page::Downloads,5,Color::from_rgba(92,190,170,255),"Downloads",None),
                (Page::Apks,6,Color::from_rgba(137,205,51,255),"Installation files",None),
            ];
            for (p,i,c,t,sub) in rows {
                if draw_sidebar_item(p,page,y,i,c,t,sub,scale,side) { page=p; scroll=0.0; }
                y+=61.0*scale;
                if p==Page::Recent || p==Page::Apks {
                    draw_line(22.0*scale,y,side-17.0*scale,y,1.0*scale,LINE);
                    y+=13.0*scale;
                }
            }
            if draw_sidebar_item(Page::Internal,page,y,7,Color::from_rgba(194,194,198,255),"Internal storage",Some("51.3 GB / 64 GB"),scale,side) {
                page=Page::Internal; current=PathBuf::from("/storage/emulated/0"); entries=list_directory(&current); scroll=0.0;
            }
            y+=72.0*scale;
            if draw_sidebar_item(Page::SdCard,page,y,8,Color::from_rgba(194,194,198,255),"SD card",Some("Not inserted"),scale,side) { page=Page::SdCard; }
            y+=72.0*scale;
            if draw_sidebar_item(Page::OneDrive,page,y,9,Color::from_rgba(30,145,220,255),"OneDrive",Some("Retrieving account information..."),scale,side) { page=Page::OneDrive; }
            y+=72.0*scale;
            if draw_sidebar_item(Page::GoogleDrive,page,y,9,Color::from_rgba(55,150,225,255),"Google Drive",Some("Connect an account"),scale,side) { page=Page::GoogleDrive; }
            let (mx,my)=mouse_position();
            if is_mouse_button_pressed(MouseButton::Left) && mx<side && my<112.0*scale && mx>side-65.0*scale { show_settings=!show_settings; }
            if show_settings {
                draw_rectangle(20.0*scale,105.0*scale,side-40.0*scale,110.0*scale,Color::from_rgba(42,42,45,255));
                draw_text("Settings",38.0*scale,145.0*scale,20.0*scale,TEXT);
                draw_text("About My Files",38.0*scale,184.0*scale,17.0*scale,MUTED);
            }
        }

        let main_x=if sidebar_open {side+1.0*scale} else {0.0};
        let main_w=sw-main_x;
        // Main toolbar
        draw_text(label(page),main_x+47.0*scale,97.0*scale,29.0*scale,TEXT);
        // sidebar toggle
        let bx=main_x+main_w-100.0*scale;
        draw_rectangle_lines(bx,77.0*scale,18.0*scale,19.0*scale,1.7*scale,TEXT);
        draw_line(bx+9.0*scale,78.0*scale,bx+9.0*scale,95.0*scale,1.3*scale,TEXT);
        // search icon
        let sx=main_x+main_w-43.0*scale; let sy=86.0*scale;
        draw_circle_lines(sx,sy,8.0*scale,1.8*scale,TEXT);
        draw_line(sx+6.0*scale,sy+6.0*scale,sx+13.0*scale,sy+13.0*scale,1.8*scale,TEXT);
        let (mx,my)=mouse_position();
        if is_mouse_button_pressed(MouseButton::Left) && my<112.0*scale {
            if mx>main_x+main_w-62.0*scale { search_open=!search_open; search.clear(); }
            else if mx>main_x+main_w-118.0*scale { sidebar_open=!sidebar_open; }
        }
        if search_open {
            draw_rectangle(main_x+35.0*scale,120.0*scale,main_w-70.0*scale,44.0*scale,Color::from_rgba(34,34,37,255));
            draw_text("Search files...",main_x+50.0*scale,149.0*scale,18.0*scale,MUTED);
            if is_key_pressed(KeyCode::Escape) { search_open=false; }
        }

        // Initial tablet state: empty main pane with centered instruction.
        if page==Page::Home {
            let hint="Select an item from the list on the left.";
            let tw=measure_text(hint,None,23.0*scale,1.0).width;
            draw_text(hint,main_x+(main_w-tw)/2.0,sh*0.545,23.0*scale,Color::from_rgba(205,205,208,255));
        } else if page==Page::SdCard || page==Page::OneDrive || page==Page::GoogleDrive {
            let msg=match page { Page::SdCard=>"No SD card inserted", Page::OneDrive=>"Sign in to your OneDrive account", _=>"Connect your Google Drive account" };
            let tw=measure_text(msg,None,20.0*scale,1.0).width;
            draw_text(msg,main_x+(main_w-tw)/2.0,sh*0.53,20.0*scale,MUTED);
        } else {
            if page!=Page::Internal {
                current=PathBuf::from("/storage/emulated/0");
                entries=list_directory(&current);
            }
            let top=130.0*scale;
            let row_h=58.0*scale;
            let available=(sh-top-20.0*scale).max(0.0);
            let max_scroll=(entries.len() as f32*row_h-available).max(0.0);
            let (_,wy)=mouse_wheel();
            if wy!=0.0 { scroll=(scroll-wy*30.0*scale).clamp(0.0,max_scroll); }
            for idx in 0..entries.len() {
                let y=top+idx as f32*row_h-scroll;
                if y<top-row_h || y>sh { continue; }
                let p=&entries[idx];
                let folder=p.is_dir();
                let icon=if folder {Color::from_rgba(222,174,53,255)} else {Color::from_rgba(150,150,155,255)};
                draw_rectangle( main_x+35.0*scale,y+14.0*scale,28.0*scale,22.0*scale,icon);
                draw_text(&name(p),main_x+82.0*scale,y+33.0*scale,19.0*scale,TEXT);
                draw_line(main_x+82.0*scale,y+row_h,sw-20.0*scale,y+row_h,0.7*scale,Color::from_rgba(52,52,55,255));
                if is_mouse_button_pressed(MouseButton::Left) && mx>main_x && my>=y && my<y+row_h && folder {
                    current=p.clone(); entries=list_directory(&current); scroll=0.0; break;
                }
            }
            if entries.is_empty() {
                let msg=if current.exists() {"This folder is empty"} else {"Storage unavailable"};
                draw_text(msg,main_x+35.0*scale,top+40.0*scale,20.0*scale,MUTED);
            }
            if is_key_pressed(KeyCode::Backspace) || is_key_pressed(KeyCode::Escape) {
                if let Some(parent)=current.parent() { current=parent.to_path_buf(); entries=list_directory(&current); scroll=0.0; }
                else { page=Page::Home; }
            }
        }
        next_frame().await;
    }
}
