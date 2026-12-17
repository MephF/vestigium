//! Muestra de la ventana con datos de prueba, para revisar el diseño sin el motor ni sonido.
//! No se instala: solo sirve para hacer capturas mientras se trabaja en la interfaz.
//!
//!     cargo run --example muestra [vacia|estanteria|sala|sala-lista|cola|desinstalar|acerca|officina|completa] [ANCHOxALTO]
//!
//! `estanteria` llena la estantería con 20 listas; `sala` abre la sala de la que suena y
//! `sala-lista` la de una que no suena.
//!
//! Las portadas salen de la caché de Vestigium, si las hay. El cielo de la ventana es el de
//! ahora; `MUESTRA_HORA=HH:MM` lo pone a otra hora y `MUESTRA_ECLIPSE=1` trae el eclipse.

use slint::{Image, ModelRc, VecModel};

slint::include_modules!();

fn cover(dir: &str, id: &str) -> Option<Image> {
    let home = std::env::var("HOME").ok()?;
    Image::load_from_path(format!("{home}/.cache/vestigium/{dir}/{id}.jpg").as_ref()).ok()
}

/// La sala con datos de prueba: la ficha de una canción, su portada girada y 40 discos.
fn room(ui: &Vestigium, playing: bool) {
    let home = std::env::var("HOME").unwrap_or_default();
    let thumbs = std::path::Path::new(&home).join(".cache/vestigium/thumbs");
    let covers: Vec<std::path::PathBuf> = std::fs::read_dir(&thumbs)
        .map(|d| d.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jpg")).collect())
        .unwrap_or_default();
    fn set_art(ui: &Vestigium, file: Option<&std::path::PathBuf>) {
        if let Some(square) = file.and_then(|f| vestigium::imago::decode(f)).map(|b| vestigium::imago::square(&b, 480))
        {
            let frames: Vec<Image> =
                vestigium::imago::label_frames(&square, 128).into_iter().map(Image::from_rgba8).collect();
            ui.set_room_frames(ModelRc::new(VecModel::from(frames)));
            ui.set_room_art(Image::from_rgba8(square));
            ui.set_room_has_art(true);
        }
    }
    if playing {
        set_art(ui, covers.first());
        // MUESTRA_CAMBIO=1: a los 2,5 s cambia de canción, para ver la animación.
        if std::env::var_os("MUESTRA_CAMBIO").is_some() {
            let weak = ui.as_weak();
            let next = covers.get(1).cloned();
            slint::Timer::single_shot(std::time::Duration::from_millis(2500), move || {
                let Some(ui) = weak.upgrade() else { return };
                set_art(&ui, next.as_ref());
                ui.set_room_song(RoomSong {
                    id: "otra".into(),
                    title: "La Leyenda Del Hada Y El Mago".into(),
                    artists: "Rata Blanca".into(),
                    album: "Magos, Espadas y Rosas".into(),
                    date_label: "Año".into(),
                    date: "1990".into(),
                    duration: "5:54".into(),
                    place: "Canción 6 de 40".into(),
                    ..Default::default()
                });
                ui.set_room_serial(2);
                // Señal para quien captura la animación: empieza ahora.
                eprintln!("cambio");
            });
        }
        ui.set_room_song(RoomSong {
            id: "lmFPBG0wtYI".into(),
            title: "Estoy Bien".into(),
            artists: "Panther".into(),
            album: "".into(),
            date_label: "Salió el".into(),
            date: "11 de octubre de 2020".into(),
            duration: "2:48".into(),
            channel: "".into(),
            views: "2,3 M".into(),
            place: "Canción 5 de 40".into(),
        });
        ui.set_room_serial(1);
    }
    // 60 discos de prueba con artista, año, género y duración: `MUESTRA_ORDEN=decada` (o
    // artista, genero, duracion) los ordena en sus cajones como en la app.
    use vestigium::genus;
    let artists = [
        "Soda Stereo",
        "Carín León",
        "Panther",
        "Aterciopelados",
        "Bomba Estéreo",
        "Café Tacvba",
        "Héroes del Silencio",
        "Mon Laferte",
    ];
    let genres = [
        Some("Rock"),
        Some("Regional mexicano"),
        None,
        Some("Rock"),
        Some("Electrónica"),
        Some("Rock"),
        Some("Rock"),
        Some("Pop"),
    ];
    let titles = ["Tiny Desk Concert", "Estoy Bien", "La Leyenda Del Hada Y El Mago", "Canción del Mariachi", "Lluvia"];
    let items: Vec<genus::Item> = (0..60)
        .map(|i| genus::Item {
            title: format!("{} {}", titles[i % titles.len()], i + 1),
            artist: artists[i % artists.len()].into(),
            year: (i % 7 != 3).then_some(1975 + (i as i32 * 7) % 50),
            genre: genres[i % genres.len()].map(str::to_owned),
            duration: 150 + (i as u32 * 37) % 500,
        })
        .collect();
    let sort = genus::Sort::from_key(&std::env::var("MUESTRA_ORDEN").unwrap_or_default());
    ui.set_room_sort(sort.key().into());
    let (places, labels) = genus::arrange(&items, sort);
    ui.set_room_cube_count(places.iter().map(|p| p.0 as i32 + 1).max().unwrap_or(0));
    let spines: Vec<Spine> = items
        .iter()
        .zip(places)
        .enumerate()
        .map(|(i, (item, (cube, pos)))| {
            let id = format!("v{i}");
            let (r, g, b) = vestigium::imago::spine_color(&id);
            let detail =
                [item.genre.clone(), item.year.map(|y| y.to_string())].into_iter().flatten().collect::<Vec<_>>();
            Spine {
                id: id.into(),
                title: item.title.clone().into(),
                artist: item.artist.clone().into(),
                color: slint::Color::from_rgb_u8(r, g, b),
                index: i as i32,
                cube: cube as i32,
                pos: pos as i32,
                detail: detail.join(" · ").into(),
                // Alguna que YouTube no da, para ver cómo queda apagada.
                unavailable: if i % 17 == 5 { "solo con YouTube Music Premium".into() } else { Default::default() },
            }
        })
        .collect();
    let labels: Vec<CubeLabel> =
        labels.into_iter().map(|(cube, text)| CubeLabel { cube: cube as i32, text: text.into() }).collect();
    ui.set_room_labels(ModelRc::new(VecModel::from(labels)));
    ui.set_room_spines(ModelRc::new(VecModel::from(spines)));
}

/// El cielo de la ventana, como en la app. `MUESTRA_HORA=HH:MM` lo pone a esa hora de hoy y
/// `MUESTRA_ECLIPSE=1` trae el eclipse (como cinco clics en el sol).
fn sky(ui: &Vestigium) -> slint::Timer {
    use std::{cell::RefCell, rc::Rc};
    use vestigium::caelum;
    let shift = std::env::var("MUESTRA_HORA").ok().and_then(|hm| {
        let (h, m) = hm.split_once(':')?;
        let want = h.parse::<i64>().ok()? * 3600 + m.parse::<i64>().ok()? * 60;
        let now = caelum::now();
        Some(want - (now.unix + now.offset).rem_euclid(86400))
    });
    let clock = move || {
        let m = caelum::now();
        caelum::Moment { unix: m.unix + shift.unwrap_or(0), ..m }
    };
    let c = ui.global::<Caelum>();
    c.set_meteor(Image::from_rgba8(caelum::meteor(120, 60)));
    let driver = Rc::new(RefCell::new(caelum::Driver::default()));
    if std::env::var_os("MUESTRA_ECLIPSE").is_some() {
        for _ in 0..5 {
            driver.borrow_mut().sun_clicked(&clock());
        }
    }
    let weak = ui.as_weak();
    let tick = move || {
        let Some(ui) = weak.upgrade() else { return };
        let c = ui.global::<Caelum>();
        let scale = ui.window().scale_factor();
        let (w, h) = ((c.get_glass_w() * scale) as u32, (c.get_glass_h() * scale) as u32);
        let now = clock();
        let (hour, minute) = now.clock();
        c.set_hour(hour);
        c.set_minute(minute);
        c.set_pixel(1.0 / scale);
        let t = driver.borrow_mut().tick(&now, w, h);
        c.set_night(t.sky.night as f32);
        let (rgb, amount) = caelum::daylight(&t.sky);
        c.set_light(slint::Color::from_rgb_u8(rgb[0], rgb[1], rgb[2]));
        c.set_daylight(amount as f32);
        let (sx, sy) = t.sun.unwrap_or((-1.0, 0.0));
        c.set_sun_x(sx as f32);
        c.set_sun_y(sy as f32);
        if std::env::var_os("MUESTRA_FUGAZ").is_some() || t.meteor.is_some() {
            let (x, y) = t.meteor.unwrap_or((0.2, 0.1));
            c.set_meteor_x(x as f32);
            c.set_meteor_y(y as f32);
            c.set_meteor_serial(c.get_meteor_serial() + 1);
        }
        if t.redraw_sky {
            c.set_sky(Image::from_rgba8(caelum::render(&t.sky, w, h)));
        }
        if t.redraw_clouds {
            c.set_clouds(Image::from_rgba8(caelum::clouds(&t.sky, w * 2, h * 3 / 4)));
        }
    };
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(500), tick);
    timer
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

    let mut lists = vec![
        ("PLOPp_anuXCrE", "NPR Tiny Desk Concerts: Mis Favoritos".to_owned(), "40 canciones".to_owned(), true),
        ("PLXab0g97CJi8", "Little Piece Of Me".to_owned(), "3301 canciones".to_owned(), false),
        ("PLsin", "Para estudiar".to_owned(), "12 canciones".to_owned(), false),
    ];
    if mode == "estanteria" {
        let names = ["Domingo lento", "Para correr", "Viaje en carretera", "Lluvia", "Clásicos", "Noche"];
        for i in 0..17 {
            // Repite las portadas que haya en la caché; una de cada tres, sin portada.
            let id = ["PLOPp_anuXCrE", "PLXab0g97CJi8", "PLsin"][i % 3];
            lists.push((
                id,
                format!("{} {}", names[i % names.len()], i / names.len() + 1),
                format!("{} canciones", 10 + i * 7),
                false,
            ));
        }
    }
    if mode != "vacia" {
        let items: Vec<PlaylistItem> = lists
            .iter()
            .map(|(id, name, sub, playing)| {
                let image = cover("covers", id);
                PlaylistItem {
                    id: (*id).into(),
                    name: name.as_str().into(),
                    subtitle: sub.as_str().into(),
                    has_cover: image.is_some(),
                    cover: image.unwrap_or_default(),
                    custom_icon: false,
                    playing: *playing,
                }
            })
            .collect();
        if mode == "sala" || mode == "sala-lista" {
            // `sala`: la de la lista que suena; `sala-lista`: la de otra, sin canción.
            let item = if mode == "sala" { items[0].clone() } else { items[1].clone() };
            ui.set_room(item);
            ui.set_room_open(true);
            room(&ui, mode == "sala");
        }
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

    let _sky = sky(&ui);
    ui.run().unwrap();
}
