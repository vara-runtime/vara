use std::fmt::Write;
use mlua::{ExternalError, ExternalResult};

use crate::hash_algos;

#[derive(PartialEq)]
enum HashAlgorithm {
    SHA256,
    SHA3,
    BLAKE3,
    KECCAK256
}

fn hash_algo_from_string(algo: &str) -> mlua::Result<HashAlgorithm> {
        match algo {
            "SHA256" => Ok(HashAlgorithm::SHA256),
            "SHA3" => Ok(HashAlgorithm::SHA3),
            "BLAKE3" => Ok(HashAlgorithm::BLAKE3),
            "KECCAK256" => Ok(HashAlgorithm::KECCAK256),
            _ => Err(mlua::Error::FromLuaConversionError {
            from: "String",
            to: "HashAlgorithm".to_string(),
            message: Some(format!("Invalid hasing algorithm {}",algo)),
        }),
    }
}

#[derive(mlua::UserData)]
pub struct CryptoHash {
    #[lua(skip)]
    hash_algorithm: HashAlgorithm,
    #[lua(skip)]
    data: Vec<u8>
}

#[mlua::userdata_impl]
impl CryptoHash {
    #[lua(skip)]
    pub fn new(hash_algorithm: String) -> mlua::Result<Self> {
        Ok(Self {
            hash_algorithm: hash_algo_from_string(&hash_algorithm)?,
            data: Vec::new()
        })
    }

    #[lua(name = "Update")]
    fn update(this: mlua::AnyUserData, data: mlua::Buffer) -> mlua::Result<mlua::AnyUserData> {
        {
            let mut crypto_hash = this.borrow_mut::<CryptoHash>()?;
            crypto_hash.data.extend_from_slice(&data.to_vec());
        }
        Ok(this)
    }

    #[lua(name = "Digest")]
    fn digest(&self,context: &mlua::Lua,encoding: &str) -> mlua::Result<mlua::Buffer> {

        let processed = match self.hash_algorithm {
            HashAlgorithm::SHA256 => hash_algos::sha256(self.data.clone()),
            HashAlgorithm::SHA3 => hash_algos::sha3(self.data.clone()),
            HashAlgorithm::KECCAK256 => hash_algos::keccak256(self.data.clone()),
            HashAlgorithm::BLAKE3 => unimplemented!(),

            _ => unreachable!()
        };

        match encoding {
            "HEX" => {
                let mut out = String::with_capacity(processed.len() * 2);

                for &b in &processed {
                    write!(&mut out, "{:02x}",b).into_lua_err()?;
                }

                context.create_buffer(out)
            },

            "BINARY" => {
                context.create_buffer(&processed)
            }

            _ => Err(format!("Invalid encoding {}",encoding).into_lua_err())
        }
    }
}