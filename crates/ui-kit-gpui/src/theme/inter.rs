use std::borrow::Cow;

#[cfg(target_os = "windows")]
const FACES: &[&[u8]] = &[
    include_bytes!("../../assets/inter/Inter-Regular.ttf"),
    include_bytes!("../../assets/inter/Inter-Medium.ttf"),
    include_bytes!("../../assets/inter/Inter-SemiBold.ttf"),
    include_bytes!("../../assets/inter/Inter-Italic.ttf"),
    include_bytes!("../../assets/inter/Inter-SemiBoldItalic.ttf"),
];
#[cfg(not(target_os = "windows"))]
const FACES: &[&[u8]] = &[];

pub(super) fn faces() -> impl Iterator<Item = Cow<'static, [u8]>> {
    FACES.iter().copied().map(Cow::Borrowed)
}
