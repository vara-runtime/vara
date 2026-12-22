use vara_util::table_builder::TableBuilder;

mod hash;
mod cipher;
mod hash_algos;

fn create_hash(_: &mlua::Lua,hash_algorithm: String) -> mlua::Result<hash::CryptoHash> {
    hash::CryptoHash::new(hash_algorithm)
}

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {

    TableBuilder::new(context.clone())?
        .add_function("Hash", create_hash)?
        .build_readonly()
}