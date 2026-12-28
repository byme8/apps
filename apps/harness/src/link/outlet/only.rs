pub struct Only<T>(Option<T>);

impl<T> Default for Only<T> {
    fn default() -> Self {
        Self(None)
    }
}

impl<T: PartialEq + Clone> Only<T> {
    pub fn changed(&mut self, now: &T) -> Option<T> {
        if self.0.as_ref() == Some(now) {
            return None;
        }
        self.0 = Some(now.clone());
        Some(now.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_told_the_first_time_and_when_it_differs() {
        let mut only = Only::default();
        assert_eq!(only.changed(&None::<u32>), Some(None));
        assert_eq!(only.changed(&None), None);
        assert_eq!(only.changed(&Some(1)), Some(Some(1)));
        assert_eq!(only.changed(&Some(1)), None);
    }
}
