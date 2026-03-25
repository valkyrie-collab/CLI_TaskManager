pub enum Done {
    Yes,
    No,
    AlreadyDone
}

impl Done {
    pub fn is_done(&self) -> bool {

        if matches!(self, Done::Yes) {
            return true;
        }

        false
    }
}