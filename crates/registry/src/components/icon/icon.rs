use gpui::{App, Image, ImageFormat, Img, StyleRefinement, Svg, Window, img, prelude::*, px, svg};
use std::sync::Arc;

/// A styled GPUI element. Masks inherit the text color, images keep their own fills.
#[derive(IntoElement)]
pub struct Icon(Graphic);

enum Graphic {
    Mask(Svg),
    Color(Img),
}

impl Icon {
    pub fn new(data: &[u8]) -> Self {
        Self(Graphic::Mask(svg().data(data).flex_none().size(px(16.0))))
    }

    pub fn original(image: Arc<Image>) -> Self {
        Self(Graphic::Color(img(image).flex_none().size(px(16.0))))
    }

    /// Reuse the same decoded image across renders of this icon.
    pub fn image(data: &[u8]) -> Arc<Image> {
        Arc::new(Image::from_bytes(ImageFormat::Svg, data.to_vec()))
    }
}

impl Styled for Icon {
    fn style(&mut self) -> &mut StyleRefinement {
        match &mut self.0 {
            Graphic::Mask(icon) => icon.style(),
            Graphic::Color(icon) => icon.style(),
        }
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        match self.0 {
            Graphic::Mask(mut icon) => {
                icon.text_style()
                    .color
                    .get_or_insert(window.text_style().color);
                icon.into_any_element()
            }
            Graphic::Color(icon) => icon.into_any_element(),
        }
    }
}
