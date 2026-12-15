use crate::browser::Page;
use gpui::NavigationDirection::{self, Back, Forward};
use std::path::Path;

#[derive(Default)]
pub struct History {
    back: Vec<Page>,
    forward: Vec<Page>,
}

impl History {
    pub fn visit(&mut self, current: &Page, next: &Page) {
        if current != next {
            self.back.push(current.clone());
            self.forward.clear();
        }
    }

    pub fn available(&self, direction: NavigationDirection) -> bool {
        match direction {
            Back => !self.back.is_empty(),
            Forward => !self.forward.is_empty(),
        }
    }

    pub fn step(&mut self, current: &Page, direction: NavigationDirection) -> Option<Page> {
        let (from, to) = match direction {
            Back => (&mut self.back, &mut self.forward),
            Forward => (&mut self.forward, &mut self.back),
        };
        let next = from.pop()?;
        to.push(current.clone());
        Some(next)
    }

    pub fn forget(&mut self, path: &Path) {
        for stack in [&mut self.back, &mut self.forward] {
            stack.retain(|p| !matches!(p,Page::Folder(dir) if dir.starts_with(path)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Back, Forward, History, Page};
    #[test]
    fn back_forward_and_branch() {
        let mut h = History::default();
        let folder = Page::Folder("/demo".into());
        h.visit(&Page::Projects, &folder);
        assert!(h.step(&folder, Back) == Some(Page::Projects));
        assert!(h.step(&Page::Projects, Back).is_none());
        h.visit(&Page::Projects, &Page::Projects);
        assert!(h.step(&Page::Projects, Forward) == Some(folder.clone()));
        h.step(&folder, Back);
        h.visit(&Page::Projects, &Page::Storage);
        assert!(!h.available(Forward));
        assert!(h.step(&Page::Storage, Back) == Some(Page::Projects));
    }
    #[test]
    fn trash_prunes_both_directions() {
        let mut h = History::default();
        let folder = Page::Folder("/demo".into());
        let child = Page::Folder("/demo/src".into());
        h.visit(&folder, &Page::Projects);
        h.visit(&Page::Projects, &child);
        h.step(&child, Back);
        h.forget("/demo".as_ref());
        assert!(!h.available(Back) && !h.available(Forward));
    }
}
