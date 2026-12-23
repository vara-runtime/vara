use std::fmt::Write;
use mlua::{ExternalError, ExternalResult};
use sha3::Digest;

use crate::hash_algos;

#[derive(PartialEq)]
enum HashAlgorithm {
    SHA256,
    BLAKE3,
    KECCAK256
}

fn hash_algo_from_string(algo: &str) -> mlua::Result<HashAlgorithm> {
        match algo {
            "SHA256" => Ok(HashAlgorithm::SHA256),
            "BLAKE3" => Ok(HashAlgorithm::BLAKE3),
            "KECCAK256" => Ok(HashAlgorithm::KECCAK256),
            _ => Err(mlua::Error::FromLuaConversionError {
            from: "String",
            to: "HashAlgorithm".to_string(),
            message: Some(format!("Invalid hashing algorithm {}",algo)),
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

    #[lua(name="Hmac")]
    fn hmac(&self,context: &mlua::Lua,key: mlua::Buffer,encoding: &str) -> mlua::Result<mlua::Buffer> {
        let key = key.to_vec();

        let processed = match self.hash_algorithm {
            HashAlgorithm::SHA256 => hmac(&key,&self.data,64,|data| hash_algos::sha256(data.to_vec())),
            HashAlgorithm::KECCAK256 => hmac(&key,&self.data,136,|data| sha3::Keccak256::digest(&data).to_vec()),
            HashAlgorithm::BLAKE3 => return Err("HMAC is not supported for BLAKE3 cryptohashes".into_lua_err()),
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

    #[lua(name = "Digest")]
    fn digest(&self,context: &mlua::Lua,encoding: &str) -> mlua::Result<mlua::Buffer> {

        let processed = match self.hash_algorithm {
            HashAlgorithm::SHA256 => hash_algos::sha256(self.data.clone()),
            HashAlgorithm::KECCAK256 => {
                sha3::Keccak256::digest(&self.data).to_vec()
            },
            HashAlgorithm::BLAKE3 => {
                blake3::hash(&self.data).as_bytes().to_vec()
            },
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

fn hmac<F>(key: &[u8],message: &[u8], block_size: usize,hash: F) -> Vec<u8> where F: Fn(&[u8]) -> Vec<u8>, {

    let mut key = if key.len() > block_size {
        hash(key)
    } else {
        key.to_vec()
    };

    key.resize(block_size, 0);

    let mut inner_key = key.clone();
    let mut outer_key = key;


    for byte in &mut inner_key {
        *byte ^= 0x36;
    }

    for byte in &mut outer_key {
        *byte ^= 0x5c;
    }

    let mut inner_data = inner_key;
    inner_data.extend_from_slice(message);

    let inner_hash = hash(&inner_data);

    let mut outer_data = outer_key;
    outer_data.extend_from_slice(&inner_hash);

    hash(&outer_data)
}