mod around;
mod beside;
mod board;
mod change;
mod compose;
mod console;
mod intent;
mod limits;
mod row;
mod standing;
mod threads;
mod together;

use ts_rs::Config;

pub const FLAG: &str = "--print-types";
pub const FILE: &str = "=== ";

macro_rules! declared {
    ($config:expr, $($named:ty),+ $(,)?) => {
        vec![$(<$named>::decl($config)),+]
    };
}
use declared;

type File = (&'static str, fn(&Config) -> Vec<String>);

const FILES: [File; 12] = [
    ("intent", intent::all),
    ("change", change::all),
    ("row", row::all),
    ("standing", standing::all),
    ("threads", threads::all),
    ("compose", compose::all),
    ("together", together::all),
    ("around", around::all),
    ("board", board::all),
    ("beside", beside::all),
    ("console", console::all),
    ("limits", limits::all),
];

pub fn print() {
    let config = Config::new().with_large_int("number");
    for (name, all) in FILES {
        println!("{FILE}{name}");
        for declaration in all(&config) {
            println!("export {declaration}\n");
        }
    }
}
