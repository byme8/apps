use crate::link::compose::message_box::KeptImage;
use crate::pages::pictures::Pictures;
use crate::thread::message::ImageFile;

pub fn images(files: &[ImageFile], pictures: &Pictures) -> Vec<KeptImage> {
    let files = files.iter().map(|file| KeptImage {
        name: file.0.clone(),
        address: pictures.address_of(file),
    });
    files.collect()
}
