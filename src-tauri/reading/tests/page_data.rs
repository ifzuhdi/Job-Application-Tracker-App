//! Reading a link: the job data the page declares. Every page and company here is made up.
use std::cell::RefCell;
use tracker_reading::{read, Draft, Failure, Fetched, News, Outside, Source};

/// Serves one saved page and remembers what was asked for.
struct Saved {
    page: Result<Fetched, Failure>,
    asked: RefCell<Vec<String>>,
}

impl Saved {
    fn page(html: &str) -> Self {
        Saved { page: Ok(Fetched { url: "https://jobs.example.com/4821".into(), html: html.into() }), asked: RefCell::default() }
    }
    fn failing(failure: Failure) -> Self {
        Saved { page: Err(failure), asked: RefCell::default() }
    }
}

impl Outside for Saved {
    fn fetch(&self, url: &str) -> Result<Fetched, Failure> {
        self.asked.borrow_mut().push(url.into());
        self.page.clone()
    }
    fn render(&self, _url: &str) -> Result<String, Failure> {
        self.page.clone().map(|page| page.html)
    }
}

fn posting(json: &str) -> String {
    format!(
        r#"<!doctype html><html><head><title>Jobs</title>
        <script type="application/ld+json">{{"@context":"https://schema.org","@type":"WebSite","name":"Jobs"}}</script>
        <script type="application/ld+json">{json}</script></head><body><h1>A job</h1></body></html>"#
    )
}

fn link(outside: &Saved) -> Result<Draft, Failure> {
    read(Source::Link("https://jobs.example.com/4821?utm_source=mail".into()), outside, &mut |_| {})
}

const FULL: &str = r#"{
  "@context": "https://schema.org", "@type": "JobPosting",
  "title": "Data Platform Engineer (m/w/d)",
  "datePosted": "2026-12-15",
  "validThrough": "2027-01-15T23:59:00+01:00",
  "hiringOrganization": { "@type": "Organization", "name": "Halden Systems GmbH" },
  "jobLocation": { "@type": "Place", "address": { "@type": "PostalAddress", "addressLocality": "Bremen", "addressCountry": "DE" } },
  "baseSalary": { "@type": "MonetaryAmount", "currency": "EUR", "value": { "@type": "QuantitativeValue", "value": 58000, "unitText": "YEAR" } },
  "description": "<p>Halden Systems entwickelt Leitstände.</p><ul><li>Datenplattform weiterentwickeln</li></ul>"
}"#;

#[test]
fn the_declared_job_data_fills_the_fields() {
    let outside = Saved::page(&posting(FULL));
    let draft = link(&outside).unwrap();
    assert_eq!(draft.job_title.as_deref(), Some("Data Platform Engineer (m/w/d)"));
    assert_eq!(draft.company.as_deref(), Some("Halden Systems GmbH"));
    assert_eq!(draft.city.as_deref(), Some("Bremen"));
    assert_eq!((draft.salary.as_deref(), draft.currency.as_deref()), (Some("58000"), Some("EUR")));
    // Dates as the posting writes them, never moved by a time zone.
    assert_eq!((draft.posted_date.as_deref(), draft.deadline.as_deref()), (Some("2026-12-15"), Some("2027-01-15")));
    assert_eq!(draft.link, "https://jobs.example.com/4821?utm_source=mail");
    assert_eq!(draft.source, "jobs.example.com");
    assert_eq!(*outside.asked.borrow(), ["https://jobs.example.com/4821?utm_source=mail"]);
}

#[test]
fn what_the_page_does_not_state_stays_empty() {
    let outside = Saved::page(&posting(r#"{"@context":"https://schema.org","@type":"JobPosting","title":"Field Technician"}"#));
    let draft = link(&outside).unwrap();
    assert_eq!(draft.job_title.as_deref(), Some("Field Technician"));
    assert_eq!((draft.company, draft.city, draft.salary, draft.currency), (None, None, None, None));
    assert_eq!((draft.posted_date, draft.deadline), (None, None));
    assert_eq!((draft.profile, draft.tasks, draft.quals), (None, None, None));
}

#[test]
fn a_page_without_job_data_gives_an_empty_draft_with_the_link() {
    let outside = Saved::page("<html><head><title>Telemetry Engineer at Northwind</title></head><body>Hello</body></html>");
    let draft = link(&outside).unwrap();
    assert_eq!(draft.job_title, None);
    assert_eq!(draft.link, "https://jobs.example.com/4821?utm_source=mail");
}

#[test]
fn job_data_inside_a_graph_or_list_and_with_several_types_is_found() {
    let graph = r#"{"@context":"https://schema.org","@graph":[{"@type":"Organization","name":"Other"},
        {"@type":["JobPosting","Thing"],"title":"Buyer","hiringOrganization":"Lumen Aerospace"}]}"#;
    let draft = link(&Saved::page(&posting(graph))).unwrap();
    assert_eq!((draft.job_title.as_deref(), draft.company.as_deref()), (Some("Buyer"), Some("Lumen Aerospace")));

    let list = r#"[{"@type":"BreadcrumbList"},{"@type":"JobPosting","title":"Planner"}]"#;
    assert_eq!(link(&Saved::page(&posting(list))).unwrap().job_title.as_deref(), Some("Planner"));
}

#[test]
fn a_broken_block_is_skipped_and_line_breaks_inside_strings_are_read() {
    let page = format!(
        "{}<script type=\"application/ld+json\">{{ broken </script>",
        posting("{\"@type\":\"JobPosting\",\"title\":\"Optics\nEngineer\"}")
    );
    assert_eq!(link(&Saved::page(&page)).unwrap().job_title.as_deref(), Some("Optics Engineer"));
}

#[test]
fn entities_and_tags_in_short_values_are_cleaned() {
    let json = r#"{"@type":"JobPosting","title":"<b>R&amp;D Engineer</b> &#8211; Sensors","hiringOrganization":{"name":"Br&uuml;ckner &amp; S&ouml;hne"},
        "jobLocation":[{"address":{"addressLocality":"M&uuml;nchen"}},{"address":{"addressLocality":"Köln"}}]}"#;
    let draft = link(&Saved::page(&posting(json))).unwrap();
    assert_eq!(draft.job_title.as_deref(), Some("R&D Engineer – Sensors"));
    assert_eq!(draft.company.as_deref(), Some("Brückner & Söhne"));
    assert_eq!(draft.city.as_deref(), Some("München, Köln"));
}

#[test]
fn a_job_in_several_offices_names_each_office_once() {
    let place = |city: &str| format!(r#"{{"@type":"Place","address":{{"@type":"PostalAddress","addressLocality":"{city}"}}}}"#);
    let places = ["Bremen", "Jena", "Bremen", "Kiel"].map(place).join(",");
    let json = format!(r#"{{"@type":"JobPosting","title":"Optics Engineer","jobLocation":[{places}]}}"#);
    assert_eq!(link(&Saved::page(&posting(&json))).unwrap().city.as_deref(), Some("Bremen, Jena, Kiel"));
}

#[test]
fn a_remote_job_without_a_city_says_remote() {
    let json = r#"{"@type":"JobPosting","title":"Backend Developer","jobLocationType":"TELECOMMUTE"}"#;
    assert_eq!(link(&Saved::page(&posting(json))).unwrap().city.as_deref(), Some("Remote"));
}

#[test]
fn a_salary_is_filled_only_when_it_is_a_yearly_amount() {
    let salary = |base: &str| {
        let json = format!(r#"{{"@type":"JobPosting","title":"Buyer","baseSalary":{base}}}"#);
        link(&Saved::page(&posting(&json))).unwrap().salary
    };
    // A range fills its lower end, as the posting shows it.
    assert_eq!(salary(r#"{"currency":"EUR","value":{"minValue":"55000","maxValue":65000,"unitText":"YEAR"}}"#).as_deref(), Some("55000"));
    assert_eq!(salary(r#"{"currency":"EUR","value":{"value":4200,"unitText":"MONTH"}}"#), None);
    assert_eq!(salary(r#"{"currency":"EUR","value":{"value":0}}"#), None);
    assert_eq!(salary(r#"{"currency":"EUR","value":52000.5}"#).as_deref(), Some("52000.5"));
}

#[test]
fn every_found_field_is_reported_as_it_is_found() {
    let outside = Saved::page(&posting(FULL));
    let mut found = Vec::new();
    read(Source::Link("https://jobs.example.com/4821".into()), &outside, &mut |news| {
        if let News::Field(name, value) = news {
            found.push((name, value.to_string()))
        }
    }).unwrap();
    let names: Vec<_> = found.iter().map(|(name, _)| *name).collect();
    assert_eq!(names, ["job_title", "company", "city", "salary", "currency", "posted_date", "deadline"]);
    assert_eq!(found[2].1, "Bremen");
}

#[test]
fn only_web_links_are_fetched() {
    for typed in ["ftp://jobs.example.com/1", "javascript:alert(1)", "file:///C:/jobs.html", "jobs.example.com/1", "https://", ""] {
        let outside = Saved::page(&posting(FULL));
        let failure = read(Source::Link(typed.into()), &outside, &mut |_| {}).unwrap_err();
        assert_eq!(failure, Failure::NotALink, "{typed}");
        assert!(outside.asked.borrow().is_empty(), "{typed}");
    }
    // Spaces around a pasted link are fine.
    let outside = Saved::page(&posting(FULL));
    assert!(read(Source::Link("  https://jobs.example.com/4821\n".into()), &outside, &mut |_| {}).is_ok());
}

#[test]
fn a_failed_download_says_why() {
    for failure in [Failure::Blocked, Failure::Login, Failure::Gone, Failure::TooLarge, Failure::TooSlow, Failure::Broken] {
        assert_eq!(link(&Saved::failing(failure.clone())).unwrap_err(), failure);
    }
    assert_eq!(Failure::Blocked.to_string(), "The site may block apps or need a login. Your link is kept. Paste the posting text, or fill in the fields below yourself.");
}

#[test]
fn job_data_written_into_the_page_itself_is_read_too() {
    let page = r#"<html><body><nav><span itemprop="title">Menu</span></nav>
      <div itemscope itemtype="http://schema.org/JobPosting">
        <h1 itemprop="title">Optics Engineer (m/w/d)</h1>
        <div itemprop="hiringOrganization" itemscope itemtype="http://schema.org/Organization"><span itemprop="name">Lumen  Aerospace</span></div>
        <div itemprop="jobLocation" itemscope><div itemprop="address" itemscope><span itemprop="addressLocality">Jena</span></div></div>
        <meta itemprop="datePosted" content="2026-11-30">
        <time itemprop="validThrough" datetime="2027-01-31T00:00">31.01.2027</time>
        <div itemprop="baseSalary" itemscope><meta itemprop="currency" content="EUR">
          <div itemprop="value" itemscope><meta itemprop="minValue" content="61000"><meta itemprop="unitText" content="YEAR"></div></div>
        <div itemprop="description"><p>Wir bauen Optiken.</p></div>
      </div></body></html>"#;
    let draft = link(&Saved::page(page)).unwrap();
    assert_eq!(draft.job_title.as_deref(), Some("Optics Engineer (m/w/d)"));
    assert_eq!(draft.company.as_deref(), Some("Lumen Aerospace"));
    assert_eq!(draft.city.as_deref(), Some("Jena"));
    assert_eq!((draft.posted_date.as_deref(), draft.deadline.as_deref()), (Some("2026-11-30"), Some("2027-01-31")));
    assert_eq!((draft.salary.as_deref(), draft.currency.as_deref()), (Some("61000"), Some("EUR")));
}

#[test]
fn soft_hyphens_are_removed_from_read_text() {
    let json = "{\"@type\":\"JobPosting\",\"title\":\"Mess&shy;wunder\u{ad}kisten&#173;bauer\",\"hiringOrganization\":{\"name\":\"Lumen\u{ad}werke\"},\
        \"description\":\"<p>Wir ent&shy;wickeln Optiken.</p><p>Line two</p><p>Line three</p><p>Line four</p><p>Mess\u{ad}technik</p>\"}";
    let draft = link(&Saved::page(&posting(json))).unwrap();
    assert_eq!(draft.job_title.as_deref(), Some("Messwunderkistenbauer"));
    assert_eq!(draft.company.as_deref(), Some("Lumenwerke"));
    let all = format!("{draft:?}");
    assert!(!all.contains('\u{ad}') && !all.contains("shy;"), "{all}");
}
