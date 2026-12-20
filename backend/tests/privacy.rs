//! Offline integration fixtures. No spendable recipient is needed.
use veilnote_core::{
    build_request, classify, inspect_request, parse_zec,
    scan::{redact, scan},
};
use zcash_address::unified::{Address, Encoding, Receiver, Revision, Uitem};
use zcash_protocol::consensus::NetworkType;
const T: &str = "tmAMWUnnjjpM7TDb81PykSxGJpThsw453ND";
const Z: &str =
    "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w";

fn ua(transparent: bool, net: NetworkType) -> String {
    let mut items = vec![Uitem::Data(Receiver::Orchard([7; 43]))];
    if transparent {
        items.push(Uitem::Data(Receiver::P2pkh([9; 20])));
    }
    Address::try_from_items(Revision::R0, items)
        .unwrap()
        .encode(&net)
}

#[test]
fn orchard_only_can_receive_a_memo() {
    let address = ua(false, NetworkType::Test);
    let info = classify(&address).unwrap();
    assert_eq!(info.receivers, ["orchard"]);
    assert!(info.can_receive_memo && info.warnings.is_empty());
    let link = build_request(&address, Some("0.00000001"), Some("Рақмет 🧡")).unwrap();
    let p = inspect_request(&link).unwrap().remove(0);
    assert_eq!(p.address, address);
    assert_eq!(p.memo.as_deref(), Some("Рақмет 🧡"));
    assert_eq!(p.amount_zec.as_deref(), Some("0.00000001"));
}

#[test]
fn mixed_receivers_are_not_assumed_private() {
    for net in [NetworkType::Main, NetworkType::Test] {
        let info = classify(&ua(true, net)).unwrap();
        assert_eq!(info.warnings, ["ua_transparent"]);
        assert_eq!(info.receivers, ["orchard", "transparent"]);
        assert!(info.can_receive_memo);
    }
}

#[test]
fn unified_sapling_only_warns() {
    let addr="utest10c5kutapazdnf8ztl3pu43nkfsjx89fy3uuff8tsmxm6s86j37pe7uz94z5jhkl49pqe8yz75rlsaygexk6jpaxwx0esjr8wm5ut7d5s";
    assert_eq!(classify(addr).unwrap().warnings, ["sapling_limit"]);
}

#[test]
fn validate_before_encoding_even_without_a_scan() {
    for memo in [
        "dana+1@example.com",
        "8 (777) 123-45-67",
        "ИИН 000000000000",
        "ИИН 000000-000000",
        "701.000.0000",
        "ЖСН 000000000000",
        "4111 1111 1111 1111",
        "KZ00 0000 0000 0000 0000",
        Z,
        "a\u{200b}@example.org",
        "left\u{202e}right",
        "no\0",
        "12.10.2000",
    ] {
        assert_eq!(
            build_request(Z, Some("1"), Some(memo)),
            Err("sensitive_memo")
        );
    }
}

#[test]
fn redacted_link_no_longer_exposes_original_identifiers() {
    let text = "🙂 Түскі ас. +7 700 000 00 00, dana@example.org";
    let masked = redact(text, &scan(text));
    assert_eq!(masked, "🙂 Түскі ас. […], […]");
    let uri = build_request(Z, None, Some(&masked)).unwrap();
    let payment = inspect_request(&uri).unwrap().remove(0);
    assert_eq!(payment.memo, Some(masked));
    assert!(payment.memo_findings.is_empty());
}
#[test]
fn adjacent_numeric_secrets_do_not_mask_each_other() {
    let text = "000000000000 +7 700 000 00 00 4111 1111 1111 1111";
    let masked = redact(text, &scan(text));
    assert!(!masked.chars().any(|c| c.is_ascii_digit()));
}
#[test]
fn mistyped_card_still_gets_a_warning() {
    assert_eq!(scan("4111 1111 1111 1112")[0].kind, "NUMBER");
}
#[test]
fn amount_invalid_forms_and_bounds() {
    for value in [
        "1.",
        "1e3",
        "+1",
        ".1",
        "10,2",
        "21000000.00000001",
        "999999999999999999999999999",
        "1.234567891",
    ] {
        assert!(parse_zec(value).is_err(), "{value}");
    }
    assert_eq!(parse_zec("000012.31000"), Ok(1231000000));
    assert_eq!(build_request(Z, Some("0"), None), Err("invalid_amount"));
}

#[test]
fn zip321_published_vector() {
    let uri="zcash:ztestsapling10yy2ex5dcqkclhc7z7yrnjq2z6feyjad56ptwlfgmy77dmaqqrl9gyhprdx59qgmsnyfska2kez?amount=1&memo=VGhpcyBpcyBhIHNpbXBsZSBtZW1vLg&message=Thank%20you%20for%20your%20purchase";
    let p = inspect_request(uri).unwrap().remove(0);
    assert_eq!(p.memo.as_deref(), Some("This is a simple memo."));
    assert_eq!(p.message.as_deref(), Some("Thank you for your purchase"));
}

#[test]
fn uri_memo_is_unpadded_base64url() {
    let link = build_request(Z, Some("0.1000"), Some("hello")).unwrap();
    assert_eq!(link, format!("zcash:{Z}?amount=0.1&memo=aGVsbG8"));
}
#[test]
fn multi_payment_flags_second_recipient() {
    let link =
        format!("zcash:?address={T}&amount=0.1&address.4={Z}&amount.4=1&memo.4=ZEBleGFtcGxlLmNvbQ");
    let payments = inspect_request(&link).unwrap();
    assert_eq!(payments.len(), 2);
    assert_eq!(payments[0].info.warnings, ["transparent_public"]);
    assert_eq!(payments[1].index, 4);
    assert_eq!(payments[1].memo_findings[0].kind, "EMAIL");
}
#[test]
fn mixed_networks_are_rejected() {
    let link = format!("zcash:{Z}?address.1={}", ua(false, NetworkType::Main));
    assert_eq!(inspect_request(&link).unwrap_err(), "mixed_networks");
}
#[test]
fn combined_total_cannot_exceed_max_even_with_an_omitted_amount() {
    let link = format!("zcash:{Z}?amount=21000000&address.1={T}&address.2={Z}&amount.2=1");
    assert!(inspect_request(&link).is_err());
}
#[test]
fn label_and_message_are_distinct_from_memo() {
    let link = format!("zcash:{Z}?label=shop&message=person%40example.com");
    let p = inspect_request(&link).unwrap().remove(0);
    assert!(p.memo.is_none());
    assert_eq!(p.label.as_deref(), Some("shop"));
    assert!(p.info.warnings.contains(&"metadata_pii"));
}
#[test]
fn opaque_and_invalid_text_never_look_clean() {
    for memo in ["_w", "9w", "wA"] {
        let p = inspect_request(&format!("zcash:{Z}?memo={memo}"))
            .unwrap()
            .remove(0);
        assert!(p.info.warnings.contains(&"opaque_memo"));
    }
}
#[test]
fn reject_ambiguous_or_unsupported_links() {
    for uri in [
        "zcash:".into(),
        "zcash:?".into(),
        format!("zcash:{T}?memo=aGk"),
        format!("zcash:{Z}?req-unknown=1"),
        format!("zcash:{Z}?amount=1&amount=2"),
        format!("zcash:{Z}?memo=%%%"),
        format!("zcash:{Z}?memo={}", "A".repeat(684)),
        format!("zcash:{Z}?address.1=bad"),
        format!("zcash:{Z}?other=untested"),
        format!("zcash:{Z}?amount=2.123456789"),
    ] {
        assert!(inspect_request(&uri).is_err());
    }
}

#[test]
fn unstructured_personal_details_are_a_known_limit() {
    assert!(scan("Meet Dana at 24 Example Street").is_empty());
}
