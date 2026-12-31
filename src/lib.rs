// #![allow(dead_code)]
// #![allow(unused_variables)]
// #![allow(unused_assignments)]
// #![allow(clippy::type_complexity)]
// #![allow(clippy::from_over_into)]
// #![allow(clippy::module_inception)]

#[cfg(test)]
#[macro_use]
extern crate assert_matches;
#[macro_use]
extern crate log;
#[macro_use]
extern crate smallvec;

/// cached string
#[doc(hidden)]
pub mod cachestr {
    include!(concat!(env!("OUT_DIR"), "/cachestr.rs"));
}

pub mod codec;
pub mod date;
pub mod de;
pub(crate) mod error;
pub mod hessian;
#[macro_use]
mod macros;
mod misc;
pub mod prelude;
pub(crate) mod ser;

pub(crate) mod serde;
pub mod value;

pub use error::Error;
pub use hessian::{HDeserialize, HSerialize};
pub use hessian2_derive::{HessianDeserialize, HessianSerialize};

pub type Result<T> = std::result::Result<T, error::Error>;

pub use serde::*;

pub use macros::deserialize::AutoDeserialize;
#[doc(hidden)]
pub use macros::serialize::{SerializeViaHessian, SerializeViaSerde};

#[cfg(test)]
mod tests {
    use super::*;

    fn init() {
        pretty_env_logger::try_init_timed().ok();
    }

    #[test]
    fn test_to_vec() -> Result<()> {
        init();

        let v = to_vec(&vec!["foo", "bar", "qux"]);
        assert!(v.is_ok());

        info!("result: {:?}", v.map(|it| hex::encode(&it)));
        Ok(())
    }

    #[test]
    fn test_to_writer() -> Result<()> {
        init();

        let mut buf = vec![];
        let v = to_writer(&mut buf, &vec!["foo", "bar", "qux"]);
        assert!(v.is_ok());
        assert!(!buf.is_empty());

        info!("result: {}", hex::encode(&buf));

        Ok(())
    }

    #[test]
    fn test_deserialize() -> Result<()> {
        init();

        // 这里预期对应 java 中应该是 Object[2], 每个元素为 Map<String,List>
        let b = {
            let s = "72075b6f626a6563744d176a6176612e7574696c2e4c696e6b6564486173684d61700568656c6c6f7904727573745a4d910c636f6e74656e742d7479706579106170706c69636174696f6e2f6a736f6e5a";
            hex::decode(s).unwrap()
        };

        let v = get_value_from_slice(&b)?;
        assert_eq!(v[0]["hello"][0], value::Value::from("rust"));
        assert_eq!(
            v[1]["content-type"][0],
            value::Value::from("application/json")
        );
        assert!(
            matches!(&v[1], value::Value::Map(m) if m.class() == Some("java.util.LinkedHashMap"))
        );

        info!("result: {}", &v);

        Ok(())
    }
}
