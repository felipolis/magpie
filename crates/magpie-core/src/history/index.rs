//! What local models add to the history: the text read from images, which
//! joins their search entry, and vectors for search by meaning. The models
//! themselves live outside this crate; it only stores and compares results.

use crate::clip::{ClipId, ClipSummary};
use crate::error::Result;
use crate::history::History;
use crate::query::ClipFilter;
use crate::storage::{clips, index};

pub use crate::storage::index::{Relevance, VectorInput};

impl History {
    /// Image clips whose text has not been read yet, most recent first.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn unread_images(&self, limit: u32) -> Result<Vec<ClipId>> {
        index::unread_images(self.connection(), limit)
    }

    /// Stores the text read from an image (empty when it held none); the
    /// image is then found by searching for that text.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_image_text(&mut self, id: ClipId, text: &str) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::set_image_text(&transaction, id, text)?;
        transaction.commit()?;
        Ok(())
    }

    /// The text read from an image, if it held any.
    ///
    /// # Errors
    /// Fails when the database cannot be read or the clip does not exist.
    pub fn image_text(&self, id: ClipId) -> Result<Option<String>> {
        Ok(index::image_insight(self.connection(), id)?.0)
    }

    /// What the assistant says an image shows, once described.
    ///
    /// # Errors
    /// Fails when the database cannot be read or the clip does not exist.
    pub fn image_description(&self, id: ClipId) -> Result<Option<String>> {
        Ok(index::image_insight(self.connection(), id)?.1)
    }

    /// Image clips not described yet, most recent first.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn undescribed_images(&self, limit: u32) -> Result<Vec<ClipId>> {
        index::undescribed_images(self.connection(), limit)
    }

    /// Stores what an image shows (empty when it could not be described);
    /// the image is then found by searching for it.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_image_description(&mut self, id: ClipId, description: &str) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::set_image_description(&transaction, id, description)?;
        transaction.commit()?;
        Ok(())
    }

    /// Forgets every image description.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn forget_image_descriptions(&mut self) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::forget_image_descriptions(&transaction)?;
        transaction.commit()?;
        Ok(())
    }

    /// Forgets the text read from every image.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn forget_image_text(&mut self) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::forget_image_text(&transaction)?;
        transaction.commit()?;
        Ok(())
    }

    /// Clips that have no vector from `model` yet, most recent first, with
    /// what to give the model for each. Secrets never get a vector.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn without_vector(&self, model: &str, limit: u32) -> Result<Vec<(ClipId, VectorInput)>> {
        index::without_vector(self.connection(), model, limit)
    }

    /// Stores a clip's vector. It must be of unit length.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_vector(&mut self, id: ClipId, model: &str, vector: &[f32]) -> Result<()> {
        index::set_vector(self.connection(), id, model, vector)
    }

    /// Forgets every vector.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn forget_vectors(&mut self) -> Result<()> {
        index::forget_vectors(self.connection())
    }

    /// The clips related in meaning to a query vector of unit length, as
    /// `relevance` defines it, closest first with their similarity.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn similar(
        &self,
        model: &str,
        query: &[f32],
        filter: ClipFilter,
        limit: usize,
        relevance: Relevance,
    ) -> Result<Vec<(ClipSummary, f32)>> {
        index::similar(self.connection(), model, query, filter, limit, relevance)?
            .into_iter()
            .map(|(id, similarity)| Ok((clips::summary(self.connection(), id)?, similarity)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::{Capture, ClipboardContent, PngImage};
    use crate::history::RecordOutcome;
    use crate::query::ClipQuery;
    use crate::time::Timestamp;

    const MODEL: &str = "test-model";
    const NO_IDS: [ClipId; 0] = [];
    const LIMIT: u32 = 10;

    fn history() -> History {
        History::open_in_memory().expect("history opens")
    }

    fn record(history: &mut History, content: ClipboardContent) -> ClipId {
        let capture = Capture {
            content,
            source: None,
        };
        match history.record(capture, Timestamp::now()).expect("recorded") {
            RecordOutcome::Added(id) => id,
            other => panic!("expected a new clip, got {other:?}"),
        }
    }

    fn text(history: &mut History, value: &str) -> ClipId {
        record(history, ClipboardContent::plain_text(value))
    }

    fn image(history: &mut History) -> ClipId {
        let image = PngImage::from_rgba(2, 2, vec![200; 16]).expect("valid");
        record(
            history,
            ClipboardContent {
                image: Some(image),
                ..ClipboardContent::default()
            },
        )
    }

    fn found(history: &History, search: &str) -> Vec<ClipId> {
        history
            .list(&ClipQuery {
                search: search.to_owned(),
                ..ClipQuery::first_page(LIMIT)
            })
            .expect("listed")
            .into_iter()
            .map(|clip| clip.id)
            .collect()
    }

    fn similar_ids(history: &History, query: [f32; 2], min_similarity: f32) -> Vec<ClipId> {
        let relevance = Relevance {
            min_similarity,
            min_standout: 0.0,
            image_offset: 0.0,
        };
        history
            .similar(MODEL, &unit(query), ClipFilter::All, 10, relevance)
            .unwrap()
            .into_iter()
            .map(|(clip, _)| clip.id)
            .collect()
    }

    fn unit(values: [f32; 2]) -> Vec<f32> {
        let length = values.iter().map(|value| value * value).sum::<f32>().sqrt();
        values.iter().map(|value| value / length).collect()
    }

    #[test]
    fn text_read_from_an_image_makes_it_searchable() {
        let mut history = history();
        let id = image(&mut history);
        assert_eq!(history.unread_images(LIMIT).unwrap(), [id]);

        history.set_image_text(id, "Invoice nº 2026").unwrap();

        assert_eq!(history.unread_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(found(&history, "invoice"), [id]);
        assert_eq!(
            history.image_text(id).unwrap().as_deref(),
            Some("Invoice nº 2026")
        );
    }

    #[test]
    fn an_image_without_text_is_read_once() {
        let mut history = history();
        let id = image(&mut history);

        history.set_image_text(id, "").unwrap();

        assert_eq!(history.unread_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(history.image_text(id).unwrap(), None);
    }

    #[test]
    fn forgetting_image_text_takes_it_out_of_search() {
        let mut history = history();
        let id = image(&mut history);
        history.set_image_text(id, "Boarding pass").unwrap();

        history.forget_image_text().unwrap();

        assert_eq!(found(&history, "boarding"), NO_IDS);
        assert_eq!(history.unread_images(LIMIT).unwrap(), [id]);
    }

    #[test]
    fn descriptions_and_image_text_are_both_searchable() {
        let mut history = history();
        let id = image(&mut history);
        assert_eq!(history.undescribed_images(LIMIT).unwrap(), [id]);

        history.set_image_text(id, "Gate 12").unwrap();
        history
            .set_image_description(id, "A boarding pass for a flight to Lisbon.")
            .unwrap();

        assert_eq!(history.undescribed_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(found(&history, "gate"), [id]);
        assert_eq!(found(&history, "lisbon"), [id]);

        history.forget_image_descriptions().unwrap();
        assert_eq!(found(&history, "lisbon"), NO_IDS);
        assert_eq!(found(&history, "gate"), [id]);
        assert_eq!(history.image_description(id).unwrap(), None);
    }

    #[test]
    fn secrets_never_get_a_vector() {
        let mut history = history();
        let note = text(&mut history, "Lunch with Ana on Friday");
        text(&mut history, "ghp_Zq8xT2vL9mN4bR7wK1pY6cH3dF5gJ0sA8eUi");
        let picture = image(&mut history);

        let pending: Vec<ClipId> = history
            .without_vector(MODEL, LIMIT)
            .unwrap()
            .into_iter()
            .map(|(id, _)| id)
            .collect();

        assert_eq!(pending, [picture, note]);
    }

    #[test]
    fn texts_and_images_are_given_as_they_are() {
        let mut history = history();
        let note = text(&mut history, "Lunch with Ana");
        let picture = image(&mut history);

        let pending = history.without_vector(MODEL, LIMIT).unwrap();

        assert!(matches!(&pending[0], (id, VectorInput::Image(_)) if *id == picture));
        assert_eq!(
            pending[1],
            (note, VectorInput::Text("Lunch with Ana".to_owned()))
        );
    }

    #[test]
    fn closer_meanings_come_first() {
        let mut history = history();
        let close = text(&mut history, "dog");
        let far = text(&mut history, "invoice");
        let unrelated = text(&mut history, "weather");
        history.set_vector(close, MODEL, &unit([1.0, 0.1])).unwrap();
        history.set_vector(far, MODEL, &unit([1.0, 1.0])).unwrap();
        history
            .set_vector(unrelated, MODEL, &unit([0.0, 1.0]))
            .unwrap();

        assert_eq!(similar_ids(&history, [1.0, 0.0], 0.5), [close, far]);
        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap(), []);
    }

    #[test]
    fn only_clips_that_stand_out_are_related() {
        let mut history = history();
        let mut noise = Vec::new();
        for index in 0..10_u8 {
            let id = text(&mut history, &format!("note {index}"));
            let tilt = f32::from(index) * 0.02;
            history
                .set_vector(id, MODEL, &unit([0.6, 0.8 + tilt]))
                .unwrap();
            noise.push(id);
        }
        let standout = text(&mut history, "the match");
        history
            .set_vector(standout, MODEL, &unit([1.0, 0.1]))
            .unwrap();
        let strict = Relevance {
            min_similarity: 0.5,
            min_standout: 2.0,
            image_offset: 0.0,
        };

        let related = history
            .similar(MODEL, &unit([1.0, 0.0]), ClipFilter::All, 10, strict)
            .unwrap();

        assert_eq!(related.len(), 1);
        assert_eq!(related[0].0.id, standout);
    }

    #[test]
    fn nothing_is_related_when_nothing_stands_out() {
        let mut history = history();
        for index in 0..10_u8 {
            let id = text(&mut history, &format!("note {index}"));
            let tilt = f32::from(index) * 0.01;
            history
                .set_vector(id, MODEL, &unit([0.7, 0.7 + tilt]))
                .unwrap();
        }
        let strict = Relevance {
            min_similarity: 0.5,
            min_standout: 2.0,
            image_offset: 0.0,
        };

        let related = history
            .similar(MODEL, &unit([1.0, 0.0]), ClipFilter::All, 10, strict)
            .unwrap();

        assert_eq!(related.len(), 0);
    }

    #[test]
    fn images_are_lifted_to_compare_with_texts() {
        let mut history = history();
        for index in 0..10_u8 {
            let id = text(&mut history, &format!("note {index}"));
            let tilt = f32::from(index) * 0.02;
            history
                .set_vector(id, MODEL, &unit([0.6, 0.8 + tilt]))
                .unwrap();
        }
        // An image only a little more alike than the notes, as images are.
        let picture = image(&mut history);
        history
            .set_vector(picture, MODEL, &unit([0.58, 0.81]))
            .unwrap();
        let relevance = |image_offset| Relevance {
            min_similarity: 0.5,
            min_standout: 2.0,
            image_offset,
        };
        let related = |image_offset| {
            history
                .similar(
                    MODEL,
                    &unit([1.0, 0.0]),
                    ClipFilter::All,
                    10,
                    relevance(image_offset),
                )
                .unwrap()
                .into_iter()
                .map(|(clip, _)| clip.id)
                .collect::<Vec<_>>()
        };

        assert_eq!(related(0.0), NO_IDS);
        assert_eq!(related(0.2), [picture]);
    }

    #[test]
    fn vectors_of_another_model_are_redone_and_not_compared() {
        let mut history = history();
        let id = text(&mut history, "dog");
        history
            .set_vector(id, "old-model", &unit([1.0, 0.0]))
            .unwrap();

        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap().len(), 1);
        assert_eq!(similar_ids(&history, [1.0, 0.0], 0.0), NO_IDS);
    }

    #[test]
    fn forgetting_vectors_empties_search_by_meaning() {
        let mut history = history();
        let id = text(&mut history, "dog");
        history.set_vector(id, MODEL, &unit([1.0, 0.0])).unwrap();

        history.forget_vectors().unwrap();

        assert_eq!(similar_ids(&history, [1.0, 0.0], 0.0), NO_IDS);
    }
}
