use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType, Widget},
};

pub fn render_main_block(buf: &mut Buffer, area: Rect) {
    log::trace!("Rendering main block - area: {:?}", area);
    
    let app_title = Line::from(" Work Hours Tracker ".bold());
    let author = Line::from(vec![" by ".gray(), "Vlad Mehedințu ".gray().bold()]);

    let instructions = Line::from(vec![" [Q]".blue().bold(), "uit ".gray()]);

    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(app_title.centered())
        .title(instructions)
        .title_bottom(author.right_aligned())
        .render(area, buf);
    
    log::trace!("Main block rendering complete");
}
