//! The English translations of recent searches, so a search typed again, or
//! looked up again as the history changes, does not wait for the assistant.

use std::collections::{HashMap, VecDeque};

/// Searches remembered; past this, the oldest is forgotten.
const CAPACITY: usize = 256;

#[derive(Debug, Default)]
pub(crate) struct Translations {
    english: HashMap<String, String>,
    /// Searches in the order they were remembered.
    order: VecDeque<String>,
}

impl Translations {
    pub(crate) fn get(&self, search: &str) -> Option<&str> {
        self.english.get(search).map(String::as_str)
    }

    pub(crate) fn insert(&mut self, search: String, english: String) {
        if self.english.contains_key(&search) {
            return;
        }
        if self.order.len() == CAPACITY
            && let Some(oldest) = self.order.pop_front()
        {
            self.english.remove(&oldest);
        }
        self.order.push_back(search.clone());
        self.english.insert(search, english);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_a_translation() {
        let mut translations = Translations::default();

        translations.insert("navio".to_owned(), "ship".to_owned());

        assert_eq!(translations.get("navio"), Some("ship"));
        assert_eq!(translations.get("barco"), None);
    }

    #[test]
    fn forgets_the_oldest_once_full() {
        let mut translations = Translations::default();
        for index in 0..=CAPACITY {
            translations.insert(format!("search {index}"), format!("english {index}"));
        }

        assert_eq!(translations.get("search 0"), None);
        assert_eq!(translations.get("search 1"), Some("english 1"));
        assert_eq!(
            translations.get(&format!("search {CAPACITY}")),
            Some(format!("english {CAPACITY}").as_str())
        );
    }
}
