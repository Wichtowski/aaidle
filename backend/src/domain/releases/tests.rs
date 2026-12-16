use super::*;

#[test]
fn ignores_set_order_but_tracks_family_order_and_removed_details() {
    let old = normalize(
        json!({"family":["A","B"],"categoryDetails":{"nlp":{"supportedLanguages":["a","b"],"toolUse":true}}}),
    );
    let reordered = normalize(
        json!({"family":["A","B"],"categoryDetails":{"nlp":{"toolUse":true,"supportedLanguages":["b","a","a"]}}}),
    );
    assert_eq!(fingerprint(&old), fingerprint(&reordered));
    let next = normalize(
        json!({"family":["B","A"],"categoryDetails":{"nlp":{"supportedLanguages":["a","b"]}}}),
    );
    assert_eq!(
        changed_fields(&old, &next).into_iter().collect::<Vec<_>>(),
        ["categoryDetails.nlp.toolUse", "family"]
    );
}
