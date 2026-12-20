//! Use the library's decoded network and receiver set, never a string prefix.
use serde::Serialize;
use zcash_address::{unified, ConversionError, TryFromAddress, ZcashAddress};
use zcash_protocol::{consensus::NetworkType, PoolType};

#[derive(Serialize, Debug, PartialEq)]
pub struct AddressInfo {
    pub network: &'static str,
    pub kind: &'static str,
    pub receivers: Vec<&'static str>,
    pub can_receive_memo: bool,
    pub warnings: Vec<&'static str>,
}

struct Destination(NetworkType, &'static str);

type Converted = Result<Destination, ConversionError<std::convert::Infallible>>;
impl TryFromAddress for Destination {
    type Error = std::convert::Infallible;
    fn try_from_sapling(net: NetworkType, _: [u8; 43]) -> Converted {
        Ok(Self(net, "sapling"))
    }
    fn try_from_transparent_p2pkh(net: NetworkType, _: [u8; 20]) -> Converted {
        Ok(Self(net, "transparent"))
    }
    fn try_from_transparent_p2sh(net: NetworkType, _: [u8; 20]) -> Converted {
        Ok(Self(net, "transparent"))
    }
    fn try_from_tex(net: NetworkType, _: [u8; 20]) -> Converted {
        Ok(Self(net, "tex"))
    }
    fn try_from_unified(net: NetworkType, _: unified::Address) -> Converted {
        Ok(Self(net, "unified"))
    }
}

pub(crate) fn parse(address: &str) -> Result<ZcashAddress, &'static str> {
    if address.len() > 2048 || !address.bytes().all(|c| c.is_ascii_alphanumeric()) {
        return Err("invalid_address");
    }
    ZcashAddress::try_from_encoded(address).map_err(|_| "invalid_address")
}

pub fn classify(address: &str) -> Result<AddressInfo, &'static str> {
    describe(&parse(address)?)
}

pub(crate) fn describe(parsed: &ZcashAddress) -> Result<AddressInfo, &'static str> {
    let Destination(net, kind) = parsed
        .clone()
        .convert()
        .map_err(|_| "unsupported_address")?;
    let network = match net {
        NetworkType::Main => "mainnet",
        NetworkType::Test => "testnet",
        _ => return Err("unsupported_address"),
    };
    let public = parsed.can_receive_as(PoolType::TRANSPARENT);
    let sapling = parsed.can_receive_as(PoolType::SAPLING);
    let orchard = parsed.can_receive_as(PoolType::ORCHARD);
    let mut receivers = Vec::new();
    let mut warnings = Vec::new();
    if orchard {
        receivers.push("orchard");
    }
    if sapling {
        receivers.push("sapling");
        if !orchard {
            warnings.push("sapling_limit");
        }
    }
    if public {
        receivers.push("transparent");
        warnings.push(if parsed.is_transparent_only() {
            "transparent_public"
        } else {
            "ua_transparent"
        });
    }
    if kind == "tex" {
        warnings.push("tex_source");
    }
    if receivers.is_empty() {
        return Err("unsupported_address");
    }
    Ok(AddressInfo {
        network,
        kind,
        receivers,
        can_receive_memo: parsed.can_receive_memo(),
        warnings,
    })
}
