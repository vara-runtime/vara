use aes_gcm::{KeyInit, aead::Aead};
use mlua::{ExternalError, ExternalResult};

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
    key: Vec<u8>,
}

#[mlua::userdata_impl]
impl Cipher {
    #[lua(skip)]
    pub fn new(key: mlua::Buffer, algorithm: String) -> mlua::Result<Self>{
        if key.len() != 32 {
            return Err("key must be exactly 32 bytes in length".into_lua_err())
        }

        Ok(Self { 
            cipher_algorithm: cipher_algo_from_string(&algorithm)?, 
            key: key.to_vec(),
        })
    }

    #[lua(name="Encrypt")]
    fn encrypt(&self,context: &mlua::Lua,data: mlua::Buffer,nonce: mlua::Buffer) -> mlua::Result<mlua::Buffer> {
        
        let data = data.to_vec();
        let nonce_bytes: [u8;12] = nonce.to_vec()
            .as_slice()
            .try_into()
            .map_err(|_| mlua::Error::RuntimeError("AES256GCM Nonce must be exactly 12 bytes".into()))?;

        match self.cipher_algorithm {
            CipherAlgorithm::AES256GCM => {
                let nonce = aes_gcm::Nonce::from(nonce_bytes);

                let encrypted = aes_gcm::Aes256Gcm::new_from_slice(&self.key)
                    .into_lua_err()?
                    .encrypt(&nonce, data.as_ref())
                    .map_err(|_| mlua::Error::RuntimeError("AES256GCM encryption failed".into()))?;

                context.create_buffer(encrypted)
            },
            CipherAlgorithm::CHACHA20POLY1305 => {
                let nonce = chacha20poly1305::Nonce::from(nonce_bytes);

                let encrypted = chacha20poly1305::ChaCha20Poly1305::new_from_slice(&self.key)
                    .into_lua_err()?
                    .encrypt(&nonce, data.as_ref())
                    .map_err(|_| mlua::Error::RuntimeError("CHACHA20POLY1305 encryption failed".into()))?;

                context.create_buffer(encrypted)
            },
        }
    }

    #[lua(name="Decrypt")]
    fn decrypt(&self,context: &mlua::Lua,data: mlua::Buffer,nonce: mlua::Buffer) -> mlua::Result<mlua::Buffer> {
        let data = data.to_vec();
        let nonce_bytes: [u8;12] = nonce.to_vec()
            .as_slice()
            .try_into()
            .map_err(|_| mlua::Error::RuntimeError("AES256GCM Nonce must be exactly 12 bytes".into()))?;

        match self.cipher_algorithm {
            CipherAlgorithm::AES256GCM => {
                let nonce = aes_gcm::Nonce::from(nonce_bytes);

                let decrypted = aes_gcm::Aes256Gcm::new_from_slice(&self.key)
                    .into_lua_err()?
                    .decrypt(&nonce, data.as_ref())
                    .map_err(|_| mlua::Error::RuntimeError("AES256GCM decryption failed: invalid cipher text, incorrect key, incorrect nonce or authentication tag mismatch".into()))?;

                context.create_buffer(decrypted)
            },
            CipherAlgorithm::CHACHA20POLY1305 => {
                let nonce = chacha20poly1305::Nonce::from(nonce_bytes);

                let decrypted = chacha20poly1305::ChaCha20Poly1305::new_from_slice(&self.key)
                    .into_lua_err()?
                    .decrypt(&nonce, data.as_ref())
                    .map_err(|_| mlua::Error::RuntimeError("AES256GCM decryption failed: invalid cipher text, incorrect key, incorrect nonce or authentication tag mismatch".into()))?;

                context.create_buffer(decrypted)
            },
        }
    }

}