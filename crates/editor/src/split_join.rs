use super::*;

impl Editor {
    pub fn toggle_split_join(&mut self, _: &ToggleSplitJoin, _: &mut Window, cx: &mut Context<Self>) {
        let display = self.display_snapshot(cx);
        let head = self.selections.newest::<MultiBufferOffset>(&display).head();
        let snapshot = self.buffer.read(cx).snapshot(cx);

        let brackets = |buffer: &BufferSnapshot, pair: Range<BufferOffset>, _: Range<BufferOffset> |{
            matches!(buffer.chars_at(pair.start.0).next(), Some('(' | '{' | '['))
        };

        match snapshot.innermost_enclosing_bracket_ranges(head..head, Some(&brackets)) {
            Some((open, close)) => log::info!("open:{open:?}, close: {close:?}"),
            None => log::info!("no brackets around cursor"),
        }
    }
}