//! *Vestigium*: la huella. Lo que una canción deja en ti cuando termina, y lo que es un vinilo:
//! el surco es la huella que el sonido dejó en el disco. Tus listas son tu colección de discos.
//!
//! Código compartido por el motor (`vestigium`, en `cor.rs`) y la ventana (`vestigium-gui`, en
//! `facies.rs`).

pub mod annales;
pub mod arbitrium;
pub mod caelum;
pub mod custos;
pub mod genus;
pub mod imago;
pub mod lustratio;
pub mod medicus;
pub mod nexus;
pub mod nuntius;
pub mod ordo;
pub mod organum;
pub mod praecursor;
pub mod praeludium;
pub mod tabularium;
pub mod titulus;

/// *Officina*: el taller, donde se forja lo nuevo. La versión experimental (rama `dev`) se
/// compila con `--features officina` y convive con la estable: tiene su propio nombre, sus
/// comandos, sus carpetas de datos y su reproductor en el escritorio.
pub const OFFICINA: bool = cfg!(feature = "officina");

/// Nombre visible de la aplicación.
pub const APP: &str = if OFFICINA { "Vestigium Officina" } else { "Vestigium" };

/// Nombre del motor, del paquete, del lanzador (.desktop) y de las carpetas de datos.
pub const ID: &str = if OFFICINA { "vestigium-officina" } else { "vestigium" };

/// Nombre de la ventana.
pub const GUI: &str = if OFFICINA { "vestigium-officina-gui" } else { "vestigium-gui" };

/// Lema: «las huellas permanecen».
pub const MOTTO: &str = "Vestigia manent";
