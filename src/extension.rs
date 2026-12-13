use super::SuID;

pub trait SuIDExtensions {
    fn contains_id(&self, id: SuID) -> bool;
    fn has_duplicates(&self) -> bool;
}
pub trait MutSuIDExtensions {
    fn remove_duplicates(&mut self) -> &[SuID];
}
pub trait MutOptSuIDExtensions {
    fn remove_duplicates(&mut self) -> &[Option<SuID>];
    fn index_of_none(&self) -> Option<usize>;
}
pub trait SuIDstrValidation {
    fn validate_all(&self) -> bool;
}

impl SuIDstrValidation for [&str] {
    fn validate_all(&self) -> bool {
        self.iter().all(|id| SuID::validate(id).is_some())
    }
}

impl SuIDExtensions for [SuID] {
    fn has_duplicates(&self) -> bool {
        for (i, id) in self.iter().enumerate() {
            if self[i + 1..].contains(id) {
                return true;
            }
        }

        false
    }
    fn contains_id(&self, id: SuID) -> bool {
        self.contains(&id)
    }
}
impl SuIDExtensions for [Option<SuID>] {
    fn has_duplicates(&self) -> bool {
        for (i, id) in self.iter().enumerate() {
            let Some(id) = *id else {
                continue;
            };
            if self[i + 1..].contains(&Some(id)) {
                return true;
            }
        }

        false
    }
    fn contains_id(&self, id: SuID) -> bool {
        self.contains(&Some(id))
    }
}
impl MutSuIDExtensions for [SuID] {
    fn remove_duplicates(&mut self) -> &[SuID] {
        let mut write = 0;

        for read in 0..self.len() {
            let id = self[read];

            if !self[..write].contains(&id) {
                self[write] = id;
                write += 1;
            }
        }

        &self[..write]
    }
}
impl MutOptSuIDExtensions for [Option<SuID>] {
    fn remove_duplicates(&mut self) -> &[Option<SuID>] {
        let mut write = 0;

        for read in 0..self.len() {
            let id = self[read];
            if id.is_none() {
                continue;
            }

            if !self[..write].contains(&id) {
                self[write] = id;
                write += 1;
            }
        }

        self[write..].fill(None);

        &self[..write]
    }
    fn index_of_none(&self) -> Option<usize> {
        self.iter().position(Option::is_none)
    }
}
