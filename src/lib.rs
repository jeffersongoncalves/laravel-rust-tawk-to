//! Tawk.to live chat for Laravel for Rust, configured from the database.
//!
//! [`TawkToSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `tawk_to` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `tawk_to` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TawkToSettings {
    /// Tawk.to property ID (24 hex chars). Anything else = no script.
    pub property_id: Option<String>,
    /// Widget ID from the embed code, usually `default`.
    pub widget_id: String,
    /// Send the signed-in user's name and email to the chat.
    pub identify_users: bool,
    /// Kept for the PHP app (laravel-open-hours); the Rust crate always renders.
    pub only_when_open: bool,
}

impl Default for TawkToSettings {
    fn default() -> Self {
        Self {
            property_id: None,
            widget_id: "default".into(),
            identify_users: false,
            only_when_open: false,
        }
    }
}

impl Settings for TawkToSettings {
    const GROUP: &'static str = "tawk_to";
}

impl TawkToSettings {
    /// A 24-hex-char property ID and an alphanumeric widget ID.
    #[must_use]
    pub fn is_configured(&self) -> bool {
        self.property_id
            .as_deref()
            .is_some_and(|id| id.len() == 24 && id.chars().all(|c| c.is_ascii_hexdigit()))
            && !self.widget_id.is_empty()
            && self.widget_id.chars().all(|c| c.is_ascii_alphanumeric())
    }
}

/// The signed-in user sent to the chat when `identify_users` is on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Visitor {
    pub name: Option<String>,
    pub email: Option<String>,
}

/// The Tawk.to widget loader, or `""` without valid IDs.
#[must_use]
pub fn script(settings: &TawkToSettings, visitor: Option<&Visitor>, nonce: Option<&str>) -> String {
    let Some(property) = settings
        .property_id
        .as_deref()
        .filter(|_| settings.is_configured())
    else {
        return String::new();
    };
    let identify = visitor
        .filter(|_| settings.identify_users)
        .filter(|visitor| {
            visitor
                .email
                .as_deref()
                .is_some_and(|email| !email.trim().is_empty())
        })
        .map_or_else(String::new, |visitor| {
            format!(
                "\n    Tawk_API.visitor = {{ name: {}, email: {} }};",
                js(visitor.name.as_deref().unwrap_or("")),
                js(visitor.email.as_deref().unwrap_or(""))
            )
        });
    format!(
        r#"<script{}>
    var Tawk_API = Tawk_API || {{}}, Tawk_LoadStart = new Date();{identify}
    (function () {{
        var s1 = document.createElement("script"), s0 = document.getElementsByTagName("script")[0];
        s1.async = true;
        s1.src = "https://embed.tawk.to/" + {} + "/" + {};
        s1.charset = "UTF-8";
        s1.setAttribute("crossorigin", "*");
        s0.parentNode.insertBefore(s1, s0);
    }})();
</script>"#,
        nonce_attribute(nonce),
        js(property),
        js(&settings.widget_id)
    )
}

/// [`script`] with the stored settings and the request's CSP nonce. Pass the signed-in user
/// (your app's user type) as a [`Visitor`].
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render(visitor: Option<&Visitor>) -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<TawkToSettings>().await?;
    Ok(script(
        &settings,
        visitor,
        laravel::view::csp_nonce().as_deref(),
    ))
}
