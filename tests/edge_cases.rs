use clayers::merge::merge_layers;
use clayers::parse::{parse_document, Layer};

fn layer(name: &str, text: &str) -> (String, Layer) {
    (name.to_string(), parse_document(text).unwrap())
}

#[test]
fn later_layer_wins_and_source_is_kept() {
    let layers = vec![
        layer("base.conf", "port = 80\nhost = localhost\n"),
        layer("local.conf", "port = 8080\n"),
    ];
    let merged = merge_layers(&layers);
    assert_eq!(merged.get("port").unwrap().value, "8080");
    assert_eq!(merged.get("port").unwrap().source, "local.conf");
    assert_eq!(merged.get("host").unwrap().source, "base.conf");
}

#[test]
fn empty_override_leaves_base_intact() {
    let layers = vec![layer("base.conf", "a = 1\n"), layer("local.conf", "")];
    let merged = merge_layers(&layers);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged.get("a").unwrap().value, "1");
}

#[test]
fn sorted_keys_survive_the_merge() {
    let layers = vec![layer("base.conf", "zeta = 1\nalpha = 2\n")];
    let merged = merge_layers(&layers);
    let keys: Vec<&str> = merged.iter().map(|(key, _)| key).collect();
    assert_eq!(keys, vec!["alpha", "zeta"]);
}
