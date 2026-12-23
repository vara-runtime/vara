pub enum CipherAlgorithm {
    AES256GCM,
    CHACHA20POLY1305,
}

fn cipher_algo_from_string(algo: &str) -> mlua::Result<CipherAlgorithm> {
        match algo {
            "AES256GCM" => Ok(CipherAlgorithm::AES256GCM),
            "CHACHA20POLY1305" => Ok(CipherAlgorithm::CHACHA20POLY1305),
            _ => Err(mlua::Error::FromLuaConversionError {
            from: "String",
            to: "CipherAlgorithm".to_string(),
            message: Some(format!("Invalid cipher algorithm {}",algo)),
        }),
    }
}

#[derive(mlua::UserData)]
pub struct Cipher {
    #[lua(skip)]
    cipher_algorithm: CipherAlgorithm,
    #[lua(skip)]
    key: Vec<u8>
}

#[mlua::userdata_impl]
impl Cipher {
    #[lua(skip)]
    pub fn new(key: mlua::Buffer, algorithm: String) -> mlua::Result<Self>{
        Ok(Self { 
            cipher_algorithm: cipher_algo_from_string(&algorithm)?, 
            key: key.to_vec() 
        })
    }
}