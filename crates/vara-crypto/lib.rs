use vara_util::table_builder::TableBuilder;

mod hash;
mod cipher;
mod hash_algos;

fn create_hash(_: &mlua::Lua,hash_algorithm: String) -> mlua::Result<hash::CryptoHash> {
    hash::CryptoHash::new(hash_algorithm)
}

fn create_cipher(_: &mlua::Lua,(key,algorithm) : (mlua::Buffer,String)) -> mlua::Result<cipher::Cipher> {
    cipher::Cipher::new(key, algorithm)
}

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {

    TableBuilder::new(context.clone())?
        .add_function("Hash", create_hash)?
        .add_function("Cipher", create_cipher)?
        .build_readonly()
}