use crate::protocol::vars::packetvariable::PacketVariable;
use std::convert::Infallible;
use std::str::FromStr;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub enum HDirection {
    ToClient,
    ToServer,
    #[default]
    None,
}

impl FromStr for HDirection {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "TOCLIENT" => HDirection::ToClient,
            "TOSERVER" => HDirection::ToServer,
            _ => HDirection::None,
        })
    }
}

impl std::fmt::Display for HDirection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let string = match self {
            HDirection::ToClient => "TOCLIENT".to_string(),
            HDirection::ToServer => "TOSERVER".to_string(),
            HDirection::None => "NONE".to_string(),
        };
        write!(f, "{string}")
    }
}

impl PacketVariable for HDirection {
    fn from_packet(bytes: Vec<u8>) -> (Self, usize)
    where
        Self: Sized,
    {
        (
            if bool::from_packet(bytes).0 {
                HDirection::ToServer
            } else {
                HDirection::ToClient
            },
            1,
        )
    }

    fn to_packet(&self) -> Vec<u8> {
        (self == &HDirection::ToServer).to_packet()
    }
}
