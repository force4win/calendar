use std::{env, path::PathBuf};

fn main() {
    const ICON: &str = "assets/icons/icon5.png";
    println!("cargo:rerun-if-changed={ICON}");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let image = image::open(ICON).expect("No se pudo leer icon5.png");
    let image = if image.width().max(image.height()) > 256 {
        image.thumbnail(256, 256)
    } else {
        image
    };
    // Windows necesita un contenedor ICO para compilar el recurso del ejecutable.
    let path = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("agenda.ico");
    image.save(&path).expect("No se pudo preparar el recurso de Windows");
    winresource::WindowsResource::new()
        .set_icon(path.to_str().unwrap())
        .compile()
        .expect("No se pudo incorporar icon5.png al ejecutable");
}
