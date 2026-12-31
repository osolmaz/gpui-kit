use gpui::{App, IntoElement, RenderOnce, SharedString, Window};

#[cfg(feature = "text-view")]
use super::{TextView, TextViewStyle};

/// Either a plain string or a rich [`TextView`].
///
/// Without the `text-view` feature it holds a plain string only, so match it
/// with a wildcard arm when the code builds either way.
#[derive(IntoElement, Clone)]
pub enum Text {
    String(SharedString),
    #[cfg(feature = "text-view")]
    TextView(Box<TextView>),
}
impl From<SharedString> for Text {
    fn from(value: SharedString) -> Self {
        Self::String(value)
    }
}
impl From<String> for Text {
    fn from(value: String) -> Self {
        Self::String(value.into())
    }
}
impl From<&str> for Text {
    fn from(value: &str) -> Self {
        Self::String(value.to_string().into())
    }
}
#[cfg(feature = "text-view")]
impl From<TextView> for Text {
    fn from(value: TextView) -> Self {
        Self::TextView(Box::new(value))
    }
}
impl Text {
    /// Sets the style for the [`TextView`]. Does nothing for a plain string.
    #[cfg(feature = "text-view")]
    pub fn style(self, style: TextViewStyle) -> Self {
        match self {
            Self::String(value) => Self::String(value),
            Self::TextView(view) => Self::TextView(Box::new(view.style(style))),
        }
    }
    #[cfg_attr(not(feature = "text-view"), allow(unused_variables))]
    pub(crate) fn get_text(&self, cx: &App) -> SharedString {
        match self {
            Self::String(value) => value.clone(),
            #[cfg(feature = "text-view")]
            Self::TextView(view) => gpui_base::Text::from(view.inner.clone()).get_text(cx),
        }
    }
}
impl RenderOnce for Text {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        match self {
            Self::String(value) => value.into_any_element(),
            #[cfg(feature = "text-view")]
            Self::TextView(view) => (view.erase_element)(*view),
        }
    }
}
