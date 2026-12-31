use super::*;

impl Editor {
    pub fn toggle_split_join(&mut self, _: &ToggleSplitJoin, _: &mut Window, _: &mut Context<Self>) {
        log::info!("Toggle split join");
    }
}