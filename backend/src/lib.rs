//! Local Zcash preflight. No keys, wallet, network client, or persistence.
mod address;
pub mod scan;

pub use address::{classify, AddressInfo};
use scan::Finding;
use serde::Serialize;
use zcash_protocol::{
    memo::{Memo, MemoBytes},
    value::Zatoshis,
};
use zip321::{Payment, TransactionRequest};

pub const MAX_MEMO_BYTES: usize = 512;
type Check<T> = Result<T, &'static str>;

/// Parse decimal ZEC without floating point or rounding. Unspecified != zero.
pub fn parse_zec(input: &str) -> Check<u64> {
    let (whole, frac) = match input.trim().split_once('.') {
        Some((_, "")) => return Err("invalid_amount"),
        Some(pair) => pair,
        None => (input.trim(), ""),
    };
    if whole.is_empty()
        || frac.len() > 8
        || !whole
            .bytes()
            .chain(frac.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return Err("invalid_amount");
    }
    let w: u64 = whole.parse().map_err(|_| "invalid_amount")?;
    let f: u64 = format!("{frac:0<8}")
        .parse()
        .map_err(|_| "invalid_amount")?;
    w.checked_mul(100_000_000)
        .and_then(|v| v.checked_add(f))
        .filter(|&z| Zatoshis::from_u64(z).is_ok())
        .ok_or("invalid_amount")
}

pub fn format_zec(z: u64) -> String {
    let (w, f) = (z / 100_000_000, z % 100_000_000);
    if f == 0 {
        w.to_string()
    } else {
        format!("{w}.{}", format!("{f:08}").trim_end_matches('0'))
    }
}

/// This is the only outbound path. Never trust a previous scan or a browser flag.
pub fn build_request(address: &str, amount_zec: Option<&str>, memo: Option<&str>) -> Check<String> {
    let parsed = address::parse(address)?;
    let info = address::describe(&parsed)?;
    let memo_bytes = match memo.filter(|m| !m.is_empty()) {
        Some(m) => {
            if !info.can_receive_memo {
                return Err("transparent_memo");
            }
            if m.len() > MAX_MEMO_BYTES {
                return Err("memo_too_long");
            }
            if !scan::scan(m).is_empty() {
                return Err("sensitive_memo");
            }
            Some(MemoBytes::from_bytes(m.as_bytes()).map_err(|_| "invalid_memo")?)
        }
        None => None,
    };
    let amount = amount_zec
        .filter(|a| !a.trim().is_empty())
        .map(|a| {
            let z = parse_zec(a)?;
            if z == 0 {
                return Err("invalid_amount");
            }
            Zatoshis::from_u64(z).map_err(|_| "invalid_amount")
        })
        .transpose()?;
    let payment = Payment::new(parsed, amount, memo_bytes, None, None, vec![])
        .map_err(|_| "invalid_request")?;
    let request = TransactionRequest::new(vec![payment]).map_err(|_| "invalid_request")?;
    let uri = request.to_uri();
    let decoded = TransactionRequest::from_uri(&uri).map_err(|_| "invalid_request")?;
    if decoded != request {
        return Err("invalid_request");
    }
    Ok(uri)
}

#[derive(Serialize, Debug)]
pub struct PaymentView {
    pub index: usize,
    pub address: String,
    #[serde(flatten)]
    pub info: AddressInfo,
    pub amount_zec: Option<String>,
    pub memo: Option<String>,
    pub memo_findings: Vec<Finding>,
    pub label: Option<String>,
    pub message: Option<String>,
}

/// Never return a library error that may contain a submitted URI or personal data.
/// The inspector only presents requests it can explain in full.
pub fn inspect_request(uri: &str) -> Check<Vec<PaymentView>> {
    let uri = uri.trim();
    if uri.len() > 16384 || !uri.is_ascii() || uri.bytes().any(|b| b.is_ascii_control()) {
        return Err("invalid_link");
    }
    let req = TransactionRequest::from_uri(uri).map_err(|_| "invalid_link")?;
    if req.payments().is_empty() {
        return Err("invalid_link");
    }
    let mut out = Vec::new();
    let mut network = None;
    let mut total = 0_u64;
    for (&index, p) in req.payments() {
        let address = p.recipient_address().encode();
        let mut info = address::describe(p.recipient_address())?;
        if network.is_some_and(|n| n != info.network) {
            return Err("mixed_networks");
        }
        network = Some(info.network);
        if !p.other_params().is_empty() {
            return Err("unsupported_params");
        }
        let memo = match p.memo().map(Memo::try_from) {
            None | Some(Ok(Memo::Empty)) => None,
            Some(Ok(Memo::Text(t))) => Some(String::from(t)),
            _ => {
                info.warnings.push("opaque_memo");
                None
            }
        };
        let memo_findings = memo.as_deref().map(scan::scan).unwrap_or_default();
        if !memo_findings.is_empty() {
            info.warnings.push("memo_pii");
        }
        if [p.label(), p.message()]
            .into_iter()
            .flatten()
            .any(|v| !scan::scan(v).is_empty())
        {
            info.warnings.push("metadata_pii");
        }
        if let Some(amount) = p.amount() {
            total = total
                .checked_add(u64::from(amount))
                .ok_or("invalid_amount")?;
            Zatoshis::from_u64(total).map_err(|_| "invalid_amount")?;
        }
        out.push(PaymentView {
            index,
            address,
            info,
            amount_zec: p.amount().map(|a| format_zec(a.into())),
            memo,
            memo_findings,
            label: p.label().cloned(),
            message: p.message().cloned(),
        });
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    // Checksum-valid but NOT a real wallet (demo only).
    const SAPLING_TEST: &str =
        "ztestsapling1quyqjzstpsxsurcszyfpx9q4zct3sxg6rvwp68slyqsjygeyy5nzw2pf9g4jctfw9ucrzm8sp9w";
    const T_TEST: &str = "tmAMWUnnjjpM7TDb81PykSxGJpThsw453ND";

    #[test]
    fn sapling_testnet_is_valid_and_takes_memos() {
        let i = classify(SAPLING_TEST).unwrap();
        assert_eq!(
            (i.network, i.kind, i.can_receive_memo),
            ("testnet", "sapling", true)
        );
    }
    #[test]
    fn transparent_testnet_is_valid_but_no_memo() {
        let i = classify(T_TEST).unwrap();
        assert_eq!(
            (i.network, i.kind, i.can_receive_memo),
            ("testnet", "transparent", false)
        );
    }
    #[test]
    fn garbage_and_typos_are_rejected() {
        assert!(classify("hello").is_err());
        assert!(classify("").is_err());
        assert!(classify(&SAPLING_TEST[..SAPLING_TEST.len() - 1]).is_err());
    }
    #[test]
    fn sapling_gets_the_nu8_warning() {
        assert!(classify(SAPLING_TEST)
            .unwrap()
            .warnings
            .contains(&"sapling_limit"));
    }
    #[test]
    fn transparent_gets_the_public_warning() {
        assert!(classify(T_TEST)
            .unwrap()
            .warnings
            .contains(&"transparent_public"));
    }
    #[test]
    fn amounts_parse_exactly() {
        assert_eq!(parse_zec("0.01").unwrap(), 1_000_000);
        assert_eq!(parse_zec("1").unwrap(), 100_000_000);
        assert_eq!(parse_zec("0.00000001").unwrap(), 1);
        assert!(parse_zec("1.123456789").is_err());
        assert!(parse_zec("-1").is_err());
        assert!(parse_zec("abc").is_err());
        assert!(parse_zec("").is_err());
    }
    #[test]
    fn zec_formatting_is_exact() {
        assert_eq!(format_zec(1_000_000), "0.01");
        assert_eq!(format_zec(100_000_000), "1");
        assert_eq!(format_zec(1), "0.00000001");
        assert_eq!(format_zec(150_000_000), "1.5");
    }
    #[test]
    fn parse_then_format_roundtrips() {
        for s in ["0.01", "1", "0.12345678", "21000000"] {
            assert_eq!(format_zec(parse_zec(s).unwrap()), s);
        }
    }
    #[test]
    fn request_roundtrips_through_zip321_parser() {
        let uri = build_request(SAPLING_TEST, Some("0.01"), Some("Thanks for lunch")).unwrap();
        assert!(uri.starts_with("zcash:"));
        let parsed = TransactionRequest::from_uri(&uri).unwrap();
        assert_eq!(parsed.payments().len(), 1);
    }
    #[test]
    fn memo_rejected_for_transparent() {
        assert!(build_request(T_TEST, Some("1"), Some("hi")).is_err());
        assert!(build_request(T_TEST, Some("1"), None).is_ok());
    }
    #[test]
    fn oversize_memo_rejected() {
        assert!(build_request(SAPLING_TEST, None, Some(&"a".repeat(513))).is_err());
        assert!(build_request(SAPLING_TEST, None, Some(&"a".repeat(512))).is_ok());
    }
    #[test]
    fn unicode_memo_counts_bytes_not_chars() {
        assert!(build_request(SAPLING_TEST, None, Some(&"ә".repeat(257))).is_err());
        // 514 bytes
    }
    #[test]
    fn inspect_finds_personal_details_in_a_received_link() {
        let uri =
            format!("zcash:{SAPLING_TEST}?amount=0.01&memo=Q2FsbCBtZSBvbiArNyA3MDEgMTIzIDQ1IDY3");
        let v = inspect_request(&uri).unwrap();
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].amount_zec.as_deref(), Some("0.01"));
        assert_eq!(v[0].memo.as_deref(), Some("Call me on +7 701 123 45 67"));
        assert!(v[0].memo_findings.iter().any(|f| f.kind == "PHONE"));
        assert!(v[0].info.warnings.contains(&"memo_pii"));
    }
    #[test]
    fn inspect_roundtrips_russian_and_kazakh_memos() {
        for m in ["Спасибо за обед!", "Рақмет! Түскі ас үшін."] {
            let v = inspect_request(&build_request(SAPLING_TEST, None, Some(m)).unwrap()).unwrap();
            assert_eq!(v[0].memo.as_deref(), Some(m));
            assert_eq!(v[0].amount_zec, None);
        }
    }
    #[test]
    fn inspect_rejects_garbage() {
        assert!(inspect_request("hello").is_err());
        assert!(inspect_request("zcash:notanaddress").is_err());
    }
}
