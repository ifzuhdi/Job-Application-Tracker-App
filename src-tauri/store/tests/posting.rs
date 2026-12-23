mod common;
use common::*;
use tempfile::tempdir;
use tracker_store::Fields;

#[test]
fn posting_text_is_stored_whole_in_its_own_language() {
    let dir = tempdir().unwrap();
    let profile = format!("Wir entwickeln Prüfstände für Züge.\n\n{}", "Außerdem: Qualität. ".repeat(2000));
    let fields = Fields {
        profile: profile.clone(),
        tasks: "Messungen planen\nErgebnisse prüfen".into(),
        quals: "Studium der Physik".into(),
        ..titled("Optics Engineer")
    };
    open(&dir, at(2026, 3, 5, 10, 0)).create(fields).unwrap();

    let app = open(&dir, at(2026, 3, 5, 10, 0)).list().unwrap().remove(0);

    assert_eq!(app.profile, profile.trim());
    assert_eq!(app.tasks, "Messungen planen\nErgebnisse prüfen");
    assert_eq!(app.quals, "Studium der Physik");
}

#[test]
fn only_a_web_address_is_offered_to_the_browser() {
    let dir = tempdir().unwrap();
    let mut store = open(&dir, at(2026, 3, 5, 10, 0));
    let mut with_link = |link: &str| store.create(Fields { link: link.into(), ..titled("Optics Engineer") }).unwrap().id;
    let web = with_link("https://example.com/jobs/1");
    let bare = with_link("example.com/jobs/2");
    let program = with_link("C:\\Windows\\System32\\calc.exe");
    let file = with_link("file:///C:/notes.txt");
    let none = with_link("");
    let port = with_link("jobs.example.com:8443/ad");

    assert_eq!(store.web_link(&web).unwrap(), "https://example.com/jobs/1");
    assert_eq!(store.web_link(&bare).unwrap(), "https://example.com/jobs/2");
    assert_eq!(store.web_link(&port).unwrap(), "https://jobs.example.com:8443/ad");
    for id in [program, file, none] {
        assert_eq!(store.web_link(&id).unwrap_err().to_string(), "The posting link is not a web address");
    }
}
