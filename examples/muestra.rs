//! Muestra de la ventana con datos de prueba, para revisar el diseño sin el motor ni sonido.
//! No se instala: solo sirve para hacer capturas mientras se trabaja en la interfaz.
//!
//!     cargo run --example muestra [vacia|cola|desinstalar|acerca|officina|completa] [ANCHOxALTO]
//!
//! Las portadas salen de la caché de Vestigium, si las hay.

use slint::{Image, ModelRc, VecModel};

slint::include_modules!();

fn cover(dir: &str, id: &str) -> Option<Image> {
    let home = std::env::var("HOME").ok()?;
    Image::load_from_path(format!("{home}/.cache/vestigium/{dir}/{id}.jpg").as_ref()).ok()
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let ui = Vestigium::new().unwrap();
    if let Some((w, h)) = std::env::args().nth(2).and_then(|s| {
        let (w, h) = s.split_once('x')?;
        Some((w.parse().ok()?, h.parse().ok()?))
    }) {
        ui.window().set_size(slint::LogicalSize::new(w, h));
    }

    if mode == "completa" {
        ui.window().set_fullscreen(true);
    }
    if mode == "officina" {
        ui.set_app_name("Vestigium Officina".into());
        ui.set_motto("Versión experimental".into());
        ui.set_experimental(true);
    }

    let lists = [
        ("PLOPp_anuXCrE", "NPR Tiny Desk Concerts: Mis Favoritos", "40 canciones", true),
        ("PLXab0g97CJi8", "Little Piece Of Me", "3301 canciones", false),
        ("PLsin", "Para estudiar", "12 canciones", false),
    ];
    if mode != "vacia" {
        let items: Vec<PlaylistItem> = lists
            .iter()
            .map(|(id, name, sub, playing)| {
                let image = cover("covers", id);
                PlaylistItem {
                    id: (*id).into(),
                    name: (*name).into(),
                    subtitle: (*sub).into(),
                    has_cover: image.is_some(),
                    cover: image.unwrap_or_default(),
                    custom_icon: false,
                    playing: *playing,
                }
            })
            .collect();
        ui.set_playlists(ModelRc::new(VecModel::from(items)));

        ui.set_now_active(true);
        ui.set_now_title("Mac Miller: NPR Music Tiny Desk Concert".into());
        ui.set_now_list("NPR Tiny Desk Concerts: Mis Favoritos".into());
        if let Some(image) = cover("thumbs", "ZVEeAxeyAPU") {
            ui.set_now_cover(image);
            ui.set_now_has_cover(true);
        }
        ui.set_now_volume(70.0);
        ui.set_now_artist("NPR Music".into());
        ui.set_now_position(191.0);
        ui.set_now_duration(1397.0);
    }

    if mode == "cola" {
        let titles = [
            "Anderson .Paak & The Free Nationals: NPR Music Tiny Desk Concert",
            "Mac Miller: NPR Music Tiny Desk Concert",
            "Tyler, The Creator: Tiny Desk (Home) Concert",
            "Mac DeMarco: NPR Music Tiny Desk Concert",
            "Daniel Caesar: NPR Music Tiny Desk Concert",
            "Tash Sultana: NPR Music Tiny Desk Concert",
            "Lizzo: NPR Music Tiny Desk Concert",
            "Phoebe Bridgers: Tiny Desk (Home) Concert",
            "H.E.R.: NPR Music Tiny Desk Concert",
            "Megan Thee Stallion: Tiny Desk (Home) Concert",
        ];
        let items: Vec<QueueItem> = titles
            .iter()
            .enumerate()
            .map(|(i, t)| QueueItem {
                index: i as i32,
                title: (*t).into(),
                artist: "NPR Music".into(),
                duration: format!("{}:{:02}", 12 + i * 3 % 11, i * 17 % 60).into(),
                current: i == 1,
            })
            .collect();
        ui.set_queue_total(items.len() as i32);
        ui.set_queue(ModelRc::new(VecModel::from(items)));
        ui.set_queue_open(true);
    }
    ui.set_version(env!("VESTIGIUM_VERSION").into());
    if mode == "acerca" {
        ui.set_about_open(true);
    }
    if mode == "desinstalar" {
        ui.set_uninstall_command("vestigium purge --yes && sudo pacman -R vestigium".into());
        ui.set_uninstall_keep_command("sudo pacman -R vestigium".into());
        ui.set_uninstall_pacman(true);
        ui.set_uninstall_open(true);
    }

    ui.run().unwrap();
}
