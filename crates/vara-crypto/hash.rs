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
            "KECCAK25" => Ok(HashAlgorithm::KECCAK256),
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


        }
        Ok(this)
    }

    #[lua(name = "Digest")]
    fn digest(&self,context: &mlua::Lua) -> mlua::Result<mlua::Buffer> {
        context.create_buffer(&self.data)
    }
}