use crate::desk::talk::Talk;
use crate::thread::message::ImageFile;

impl Talk {
    pub(super) fn takes_images(&self) -> bool {
        self.harness().is_none_or(|harness| harness.images)
    }

    pub fn refuses_pictures(&self, images: &[ImageFile]) -> bool {
        !images.is_empty() && !self.takes_images()
    }

    fn refusal(&self, images: &[ImageFile], remedy: &str) -> Option<String> {
        let agent = self.thread.agent();
        self.refuses_pictures(images)
            .then(|| format!("{agent} does not take images. {remedy}, or pick another agent."))
    }

    pub fn refusal_of_box(&self) -> Option<String> {
        self.refusal(self.in_box.kept(), "Remove them")
    }

    pub fn refusal_of_queue(&self) -> Option<String> {
        let next = self.thread.queue().messages().next()?;
        self.refusal(&next.images, "Remove the message")
    }
}
