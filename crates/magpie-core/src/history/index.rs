//! What local models add to the history: the text read from images, which
//! joins their search entry, and vectors for search by meaning. The models
//! themselves live outside this crate; it only stores and compares results.

use crate::clip::{ClipId, ClipSummary};
use crate::error::Result;
use crate::history::History;
use crate::query::ClipFilter;
use crate::storage::{clips, index};

pub use crate::storage::index::{PendingVector, Relevance, VectorInput, VectorSource};

impl History {
    /// Image clips whose text has not been read yet, most recent first.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn unread_images(&self, limit: u32) -> Result<Vec<ClipId>> {
        index::unread_images(self.connection(), limit)
    }

    /// Stores the text read from an image (empty when it held none), and how
    /// many lines of words in it could not be read; the image is then found
    /// by searching for that text.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_image_text(&mut self, id: ClipId, text: &str, unread_lines: u32) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::set_image_text(&transaction, id, text, unread_lines)?;
        transaction.commit()?;
        Ok(())
    }

    /// Image clips with lines of words that could not be read, for the
    /// assistant to transcribe, most recent first.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn untranscribed_images(&self, limit: u32) -> Result<Vec<ClipId>> {
        index::untranscribed_images(self.connection(), limit)
    }

    /// Stores the whole text of an image as the assistant transcribed it
    /// (empty when it could not), in place of what was read.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_image_transcript(&mut self, id: ClipId, text: &str) -> Result<()> {
        let transaction = self.database.transaction()?;
        index::set_image_transcript(&transaction, id, text)?;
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

    /// The vectors clips are missing from `model`, most recent clip first,
    /// with what to give the model for each. Images and texts of three words
    /// or more get one of their content, and images with words found in them
    /// one of those words too; secrets never get any.
    ///
    /// # Errors
    /// Fails when the database cannot be read.
    pub fn without_vector(&self, model: &str, limit: u32) -> Result<Vec<PendingVector>> {
        index::without_vector(self.connection(), model, limit)
    }

    /// Stores a clip's vector made from `source`. It must be of unit length.
    ///
    /// # Errors
    /// Fails when the database cannot be written.
    pub fn set_vector(
        &mut self,
        id: ClipId,
        source: VectorSource,
        model: &str,
        vector: &[f32],
    ) -> Result<()> {
        index::set_vector(self.connection(), id, source, model, vector)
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

    const RELEVANCE: Relevance = Relevance {
        min_similarity: 0.15,
        min_share_of_best: 0.5,
    };

    fn similar_ids(history: &History, query: [f32; 3]) -> Vec<ClipId> {
        history
            .similar(MODEL, &unit(query), ClipFilter::All, 10, RELEVANCE)
            .unwrap()
            .into_iter()
            .map(|(clip, _)| clip.id)
            .collect()
    }

    fn unit(values: [f32; 3]) -> Vec<f32> {
        let length = values.iter().map(|value| value * value).sum::<f32>().sqrt();
        values.iter().map(|value| value / length).collect()
    }

    /// A text clip with a vector.
    /// Notes about other things, so search by meaning has enough clips to
    /// tell what they share. None is close to the queries of the tests.
    fn background(history: &mut History) {
        let vectors = [
            [0.1, 1.0, 0.2],
            [0.2, 0.1, 1.0],
            [0.0, 0.9, 0.4],
            [0.1, 0.4, 0.9],
            [0.2, 1.0, 0.0],
            [0.0, 0.2, 1.0],
            [0.1, 0.7, 0.7],
            [0.3, 0.8, 0.3],
        ];
        for (index, vector) in vectors.into_iter().enumerate() {
            embedded(
                history,
                &format!("a note about something else {index}"),
                vector,
            );
        }
    }

    fn embedded(history: &mut History, name: &str, vector: [f32; 3]) -> ClipId {
        let id = text(history, name);
        history
            .set_vector(id, VectorSource::Content, MODEL, &unit(vector))
            .unwrap();
        id
    }

    #[test]
    fn text_read_from_an_image_makes_it_searchable() {
        let mut history = history();
        let id = image(&mut history);
        assert_eq!(history.unread_images(LIMIT).unwrap(), [id]);

        history.set_image_text(id, "Invoice nº 2026", 0).unwrap();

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

        history.set_image_text(id, "", 0).unwrap();

        assert_eq!(history.unread_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(history.image_text(id).unwrap(), None);
    }

    #[test]
    fn text_in_another_script_is_transcribed_once() {
        let mut history = history();
        let id = image(&mut history);
        history.set_image_text(id, "15:30", 2).unwrap();
        assert_eq!(history.untranscribed_images(LIMIT).unwrap(), [id]);

        history
            .set_image_transcript(id, "Встреча перенесена\nВремя: 15:30")
            .unwrap();

        assert_eq!(history.untranscribed_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(found(&history, "встреча"), [id]);
    }

    #[test]
    fn a_failed_transcript_keeps_what_was_read() {
        let mut history = history();
        let id = image(&mut history);
        history.set_image_text(id, "TK-55021", 1).unwrap();

        history.set_image_transcript(id, "").unwrap();

        assert_eq!(history.untranscribed_images(LIMIT).unwrap(), NO_IDS);
        assert_eq!(history.image_text(id).unwrap().as_deref(), Some("TK-55021"));
    }

    #[test]
    fn forgetting_image_text_forgets_what_was_left_to_transcribe() {
        let mut history = history();
        let id = image(&mut history);
        history.set_image_text(id, "", 3).unwrap();

        history.forget_image_text().unwrap();

        assert_eq!(history.untranscribed_images(LIMIT).unwrap(), NO_IDS);
    }

    #[test]
    fn forgetting_image_text_takes_it_out_of_search() {
        let mut history = history();
        let id = image(&mut history);
        history.set_image_text(id, "Boarding pass", 0).unwrap();

        history.forget_image_text().unwrap();

        assert_eq!(found(&history, "boarding"), NO_IDS);
        assert_eq!(history.unread_images(LIMIT).unwrap(), [id]);
    }

    #[test]
    fn descriptions_and_image_text_are_both_searchable() {
        let mut history = history();
        let id = image(&mut history);
        assert_eq!(history.undescribed_images(LIMIT).unwrap(), [id]);

        history.set_image_text(id, "Gate 12", 0).unwrap();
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
            .map(|pending| pending.id)
            .collect();

        assert_eq!(pending, [picture, note]);
    }

    #[test]
    fn greetings_and_links_get_no_vector() {
        let mut history = history();
        text(&mut history, "Oi");
        text(&mut history, "https://www.microsoft.com/pt-br/windows");
        let sentence = text(&mut history, "Lunch with Ana on Friday");

        let pending: Vec<ClipId> = history
            .without_vector(MODEL, LIMIT)
            .unwrap()
            .into_iter()
            .map(|pending| pending.id)
            .collect();

        assert_eq!(pending, [sentence]);
    }

    #[test]
    fn single_values_get_no_vector() {
        let mut history = history();
        text(&mut history, "+55 11 98765-4321");
        text(&mut history, "12 * 3,5 + 10%");
        let code = text(&mut history, "let total = price * quantity;");

        let pending: Vec<ClipId> = history
            .without_vector(MODEL, LIMIT)
            .unwrap()
            .into_iter()
            .map(|pending| pending.id)
            .collect();

        assert_eq!(pending, [code]);
    }

    #[test]
    fn sentences_written_without_spaces_get_a_vector() {
        let mut history = history();
        let japanese = text(&mut history, "来週の東京出張のホテルを予約しました");
        text(&mut history, "OK");

        let pending: Vec<ClipId> = history
            .without_vector(MODEL, LIMIT)
            .unwrap()
            .into_iter()
            .map(|pending| pending.id)
            .collect();

        assert_eq!(pending, [japanese]);
    }

    #[test]
    fn the_words_of_an_image_get_a_vector_made_again_when_they_change() {
        let mut history = history();
        let picture = image(&mut history);
        history
            .set_vector(
                picture,
                VectorSource::Content,
                MODEL,
                &unit([1.0, 0.0, 0.0]),
            )
            .unwrap();
        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap(), []);

        history
            .set_image_text(picture, "Gate 12 boarding at 7:40", 0)
            .unwrap();
        let words = |text: &str| PendingVector {
            id: picture,
            source: VectorSource::ImageWords,
            input: VectorInput::Text(text.to_owned()),
        };
        assert_eq!(
            history.without_vector(MODEL, LIMIT).unwrap(),
            [words("Gate 12 boarding at 7:40")]
        );

        history
            .set_vector(
                picture,
                VectorSource::ImageWords,
                MODEL,
                &unit([0.0, 1.0, 0.0]),
            )
            .unwrap();
        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap(), []);

        history
            .set_image_description(picture, "A boarding pass for a flight to Lisbon.")
            .unwrap();
        assert_eq!(
            history.without_vector(MODEL, LIMIT).unwrap(),
            [words(
                "Gate 12 boarding at 7:40\nA boarding pass for a flight to Lisbon."
            )]
        );
    }

    #[test]
    fn an_image_is_found_by_the_closer_of_its_vectors() {
        let mut history = history();
        background(&mut history);
        let picture = image(&mut history);
        history
            .set_vector(
                picture,
                VectorSource::Content,
                MODEL,
                &unit([0.0, 0.2, 1.0]),
            )
            .unwrap();
        history
            .set_vector(
                picture,
                VectorSource::ImageWords,
                MODEL,
                &unit([1.0, 0.1, 0.0]),
            )
            .unwrap();
        embedded(&mut history, "the invoice for May", [0.0, 1.0, 0.1]);
        embedded(&mut history, "rain all week long", [0.1, 0.0, 1.0]);

        assert_eq!(similar_ids(&history, [1.0, 0.0, 0.0]), [picture]);
    }

    #[test]
    fn short_clips_never_crowd_out_the_rest() {
        let mut history = history();
        let sentence = text(&mut history, "Lunch with Ana on Friday");
        for index in 0..LIMIT {
            text(&mut history, &format!("ok{index}"));
        }

        let pending = history.without_vector(MODEL, LIMIT).unwrap();

        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].id, sentence);
    }

    #[test]
    fn vectors_of_short_clips_are_not_compared() {
        let mut history = history();
        background(&mut history);
        let greeting = embedded(&mut history, "Oi", [1.0, 0.0, 0.0]);
        let ship = embedded(&mut history, "a pirate ship at sea", [0.9, 0.3, 0.0]);
        embedded(&mut history, "the invoice for May", [0.0, 1.0, 0.2]);
        embedded(&mut history, "rain all week long", [0.1, 0.2, 1.0]);

        let related = similar_ids(&history, [1.0, 0.0, 0.0]);

        assert!(!related.contains(&greeting));
        assert_eq!(related.first(), Some(&ship));
    }

    #[test]
    fn texts_and_images_are_given_as_they_are() {
        let mut history = history();
        let note = text(&mut history, "Lunch with Ana");
        let picture = image(&mut history);

        let pending = history.without_vector(MODEL, LIMIT).unwrap();

        assert!(matches!(
            &pending[0],
            PendingVector { id, source: VectorSource::Content, input: VectorInput::Image(_) }
                if *id == picture
        ));
        assert_eq!(
            pending[1],
            PendingVector {
                id: note,
                source: VectorSource::Content,
                input: VectorInput::Text("Lunch with Ana".to_owned()),
            }
        );
    }

    #[test]
    fn closer_meanings_come_first_and_far_ones_are_left_out() {
        let mut history = history();
        background(&mut history);
        let close = embedded(&mut history, "a ship at sea", [1.0, 0.1, 0.0]);
        let nearly = embedded(&mut history, "a small fishing boat", [0.9, 0.3, 0.1]);
        embedded(&mut history, "the invoice for May", [0.0, 1.0, 0.1]);
        embedded(&mut history, "rain all week long", [0.1, 0.0, 1.0]);
        embedded(&mut history, "a carrot cake recipe", [0.0, 0.7, 0.7]);

        assert_eq!(similar_ids(&history, [1.0, 0.0, 0.0]), [close, nearly]);
        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap(), []);
    }

    #[test]
    fn a_clip_close_to_everything_does_not_crowd_out_matches() {
        let mut history = history();
        background(&mut history);
        // A generic clip: as alike to the query as the match, and to the
        // rest of the history too.
        embedded(
            &mut history,
            "something rather generic here",
            [0.75, 0.6, 0.6],
        );
        let first = embedded(&mut history, "a ship at sea", [0.9, 0.3, 0.0]);
        let second = embedded(&mut history, "a pirate ship sailing", [0.85, 0.2, 0.2]);
        for (index, vector) in [[0.2, 1.0, 0.3], [0.3, 0.2, 1.0], [0.2, 0.8, 0.8]]
            .into_iter()
            .enumerate()
        {
            embedded(&mut history, &format!("a short note {index}"), vector);
        }

        let mut top = similar_ids(&history, [1.0, 0.0, 0.0]);
        top.truncate(2);
        top.sort_unstable_by_key(|id| id.get());
        assert_eq!(top, [first, second]);
    }

    #[test]
    fn too_few_clips_relate_nothing() {
        let mut history = history();
        embedded(&mut history, "a ship at sea", [1.0, 0.1, 0.0]);
        embedded(&mut history, "the invoice for May", [0.0, 1.0, 0.1]);

        assert_eq!(similar_ids(&history, [1.0, 0.0, 0.0]), NO_IDS);
    }

    #[test]
    fn a_clip_scores_the_same_under_every_filter() {
        let mut history = history();
        background(&mut history);
        let ship = embedded(&mut history, "a ship at sea", [1.0, 0.1, 0.0]);
        history.set_pinned(ship, true).unwrap();
        let score = |filter| {
            history
                .similar(MODEL, &unit([1.0, 0.0, 0.0]), filter, 10, RELEVANCE)
                .unwrap()
                .into_iter()
                .find(|(clip, _)| clip.id == ship)
                .map(|(_, similarity)| similarity)
        };

        let everywhere = score(ClipFilter::All).expect("found");
        assert_eq!(score(ClipFilter::Pinned), Some(everywhere));
    }

    #[test]
    fn vectors_of_another_model_are_redone_and_not_compared() {
        let mut history = history();
        let id = text(&mut history, "my dog loves long walks");
        history
            .set_vector(
                id,
                VectorSource::Content,
                "old-model",
                &unit([1.0, 0.0, 0.0]),
            )
            .unwrap();

        assert_eq!(history.without_vector(MODEL, LIMIT).unwrap().len(), 1);
        assert_eq!(similar_ids(&history, [1.0, 0.0, 0.0]), NO_IDS);
    }

    #[test]
    fn forgetting_vectors_empties_search_by_meaning() {
        let mut history = history();
        let id = text(&mut history, "my dog loves long walks");
        history
            .set_vector(id, VectorSource::Content, MODEL, &unit([1.0, 0.0, 0.0]))
            .unwrap();

        history.forget_vectors().unwrap();

        assert_eq!(similar_ids(&history, [1.0, 0.0, 0.0]), NO_IDS);
    }
}
