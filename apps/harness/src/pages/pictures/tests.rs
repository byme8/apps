use image::GenericImageView;

use super::*;
use crate::store::tests::support::Scratch;
use crate::thread::ThreadId;

const FRONT: &str = "picture://localhost/";

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    let picture = DynamicImage::new_rgb8(width, height);
    picture
        .write_to(&mut bytes, ImageFormat::Png)
        .expect("a picture");
    bytes.into_inner()
}

fn kept(scratch: &Scratch, bytes: &[u8]) -> (Pictures, ImageFile) {
    let data = scratch.file("data");
    let image = images::keep(&data, ThreadId(7), bytes).expect("it is kept");
    (Pictures::in_data(FRONT, &data), image)
}

fn path_of(pictures: &Pictures, image: &ImageFile) -> String {
    let address = pictures.address_of(image);
    let path = address.strip_prefix(FRONT).expect("our front");
    path.to_string()
}

fn header(answer: &Answer, wanted: &str) -> Option<String> {
    let mut headers = answer.headers.iter();
    let found = headers.find(|(name, _)| *name == wanted)?;
    Some(found.1.clone())
}

#[test]
fn a_picture_is_served_as_it_is_kept_and_may_be_cached() {
    let scratch = Scratch::new();
    let bytes = png(4, 2);
    let (pictures, image) = kept(&scratch, &bytes);
    let answer = pictures.answer(&path_of(&pictures, &image), None);
    assert_eq!(answer.status, 200);
    assert_eq!(answer.body, bytes);
    let expected = [
        ("Content-Type", Some("image/png")),
        ("X-Content-Type-Options", Some("nosniff")),
        ("Cache-Control", Some(FOREVER)),
        ("Access-Control-Allow-Origin", None),
    ];
    for (name, value) in expected {
        assert_eq!(header(&answer, name).as_deref(), value, "{name}");
    }
}

#[test]
fn a_small_one_is_at_most_as_high_as_twice_its_place() {
    let scratch = Scratch::new();
    let (pictures, image) = kept(&scratch, &png(1000, 800));
    let answer = pictures.answer(&path_of(&pictures, &image), Some(SMALL));
    let drawn = image::load_from_memory(&answer.body).expect("a picture");
    assert_eq!(drawn.dimensions(), (400, 320));

    let low = png(1000, 320);
    let (pictures, image) = kept(&scratch, &low);
    let answer = pictures.answer(&path_of(&pictures, &image), Some(SMALL));
    assert_eq!(answer.body, low, "one that is low already is left alone");
}

#[test]
fn only_a_picture_of_ours_with_the_key_of_this_run_is_served() {
    let scratch = Scratch::new();
    let (pictures, image) = kept(&scratch, &png(4, 2));
    let path = path_of(&pictures, &image);
    let (key, name) = path.split_once('/').expect("a key and a name");
    std::fs::write(pictures.folder().join("7-1.txt"), "no").expect("a file");
    std::fs::write(scratch.file("data/7-9.png"), "no").expect("a file");
    let next_run = Pictures::in_data(FRONT, &scratch.file("data"));
    assert_eq!(next_run.answer(&path, None).status, 404);
    let odd = [
        name.to_string(),
        format!("/{name}"),
        format!("{key}/7-1.txt"),
        format!("{key}/../7-9.png"),
        format!("{key}/%2e%2e%2f7-9.png"),
        format!("{key}/7-999.png"),
        format!("{key}/"),
        String::new(),
    ];
    for path in odd {
        let answer = pictures.answer(&path, None);
        assert_eq!(answer.status, 404, "{path}");
        assert_eq!(answer.body, Vec::<u8>::new());
        assert_eq!(
            header(&answer, "Cache-Control").as_deref(),
            Some("no-store")
        );
    }
}
