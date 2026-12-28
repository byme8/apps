pub mod open;
pub mod pack;
pub mod pictures;
pub mod policy;
pub mod serve;
pub mod site;

use pictures::Pictures;
use serve::Shelf;

#[derive(Clone)]
pub struct Served {
    pub shelf: Shelf,
    pub pictures: Pictures,
}
