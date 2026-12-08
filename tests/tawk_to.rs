use laravel_rust_tawk_to::{TawkToSettings, Visitor, script};

const ID: &str = "0123456789abcdef01234567";

fn settings(identify_users: bool) -> TawkToSettings {
    TawkToSettings {
        property_id: Some(ID.into()),
        identify_users,
        ..TawkToSettings::default()
    }
}

#[test]
fn renders_the_loader_and_identifies_the_visitor() {
    let visitor = Visitor {
        name: Some("Ana".into()),
        email: Some("ana@example.com".into()),
    };
    let html = script(&settings(true), Some(&visitor), Some("n"));
    assert!(html.starts_with(r#"<script nonce="n">"#));
    assert!(html.contains(&format!(
        r#""https://embed.tawk.to/" + "{ID}" + "/" + "default";"#
    )));
    assert!(html.contains(r#"Tawk_API.visitor = { name: "Ana", email: "ana@example.com" };"#));
    assert!(!script(&settings(false), Some(&visitor), None).contains("Tawk_API.visitor"));
}

#[test]
fn renders_nothing_without_valid_ids() {
    assert_eq!(script(&TawkToSettings::default(), None, None), "");
    let mut bad = settings(false);
    bad.widget_id = "a/b".into();
    assert_eq!(script(&bad, None, None), "");
}
