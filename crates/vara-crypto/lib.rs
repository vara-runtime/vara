use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use mlua::ExternalResult;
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

fn hash_password(context: &mlua::Lua,(password,salt): (mlua::Buffer,Option<mlua::Buffer>)) -> mlua::Result<mlua::Buffer> {
    let password = password.to_vec();
    let argon = Argon2::default();

    if let Some(salt) = salt {
        let password_hash = argon.hash_password_with_salt(&password, &salt.to_vec()).into_lua_err()?;
        context.create_buffer(password_hash.to_string().as_bytes())
    } else {
        let password_hash = argon.hash_password(&password).into_lua_err()?;
        context.create_buffer(password_hash.to_string().as_bytes())
    }
}

fn verify_password(_: &mlua::Lua,(password,hash): (mlua::Buffer,mlua::Buffer)) -> mlua::Result<bool> {
    let argon = Argon2::default();

    let hash_string = String::from_utf8(hash.to_vec()).into_lua_err()?;
    let parsed_hash = PasswordHash::new(&hash_string).into_lua_err()?;

    Ok(argon.verify_password(&password.to_vec(), &parsed_hash).is_ok())
}

fn random_fill(_: &mlua::Lua,(buffer,offset,length): (mlua::Buffer,usize,u32)) -> mlua::Result<()> {
    let mut data = vec![0;length as usize];
    getrandom::fill(&mut data).into_lua_err()?;

    buffer.write_bytes(offset as usize, &data);
    Ok(())
}


pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {

    TableBuilder::new(context.clone())?
        .add_function("Hash", create_hash)?
        .add_function("Cipher", create_cipher)?
        .add_function("HashPassword", hash_password)?
        .add_function("VerifyPassword", verify_password)?
        .add_function("RandomFill", random_fill)?
        .build_readonly()
}