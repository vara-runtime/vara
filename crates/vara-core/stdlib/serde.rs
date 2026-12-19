use mlua::ExternalError;
use mlua::ExternalResult;
use mlua::LuaSerdeExt;
use mlua::serde::DeserializeOptions;
use mlua::serde::SerializeOptions;

use vara_util::table_builder::TableBuilder;

const LUAU_SERIALISE_OPTION: SerializeOptions = SerializeOptions::new()
    .set_array_metatable(false)
    .serialize_none_to_null(false)
    .serialize_unit_to_null(false);

const LUAU_DESERIALISE_OPTION: DeserializeOptions = DeserializeOptions::new()
    .sort_keys(true)
    .deny_recursive_tables(false)
    .deny_unsupported_types(true);

#[derive(Debug, Clone, Copy)]
pub enum SerdeFormat {
    JSON,
    TOML,
    YAML,
}

impl mlua::FromLua for SerdeFormat {
    fn from_lua(value: mlua::Value, _: &mlua::Lua) -> mlua::prelude::LuaResult<Self> {
        let mlua::Value::String(s) = &value else {
            return Err(mlua::Error::FromLuaConversionError {
                from: value.type_name(),
                to: "SerdeFormat".to_string(),
                message: None,
            });
        };

        match s.to_string_lossy().to_ascii_uppercase().trim() {
            "JSON" => Ok(SerdeFormat::JSON),
            "TOML" => Ok(SerdeFormat::TOML),
            "YAML" => Ok(SerdeFormat::YAML),
            _ => Err(mlua::Error::FromLuaConversionError {
                from: value.type_name(),
                to: "SerdeFormat".to_string(),
                message: Some("Invalid format".to_string()),
            }),
        }
    }
}

fn decode(
    context: &mlua::Lua,
    (format, value): (SerdeFormat, mlua::LuaString),
) -> mlua::Result<mlua::Value> {
    let bytes = &value.as_bytes();

    match format {
        SerdeFormat::JSON => {
            let serialised: serde_json::Value = serde_json::from_slice(bytes).into_lua_err()?;

            context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
        }

        SerdeFormat::TOML => {
            let Ok(s) = String::from_utf8(bytes.to_vec()) else {
                return Err("TOML must be valid utf8".into_lua_err());
            };

            let serialised: toml::Value = toml::from_str(&s).into_lua_err()?;

            context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
        }

        SerdeFormat::YAML => {
            let serialised: serde_json::Value = serde_saphyr::from_slice(bytes).into_lua_err()?;

            context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
        }
    }
}

fn encode_json(context: &mlua::Lua,value: mlua::Value) -> mlua::Result<mlua::Buffer>{
    let serialised: serde_json::Value = context.from_value_with(value, LUAU_DESERIALISE_OPTION)?;
    let bytes = serde_json::to_vec(&serialised).into_lua_err()?;

    context.create_buffer(bytes)
}

fn encode_toml(context: &mlua::Lua,value: mlua::Value) -> mlua::Result<mlua::Buffer>{
    let serialised: toml::Value = context.from_value_with(value, LUAU_DESERIALISE_OPTION)?;
    let bytes = toml::to_string(&serialised)
        .into_lua_err()?
        .as_bytes()
        .to_vec();

    context.create_buffer(bytes)
}

fn encode_yaml(context: &mlua::Lua,value: mlua::Value) -> mlua::Result<mlua::Buffer>{
    // saphyr for some reason needs us to use serde_json values
    let serialised: serde_json::Value = context.from_value_with(value, LUAU_DESERIALISE_OPTION)?;

    let bytes = serde_saphyr::to_string(&serialised)
        .into_lua_err()?
        .into_bytes();

    context.create_buffer(bytes)
}

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {

    let json_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_json)?
        .build_readonly()?;

    let toml_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_toml)?
        .build_readonly()?;

    let yaml_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_yaml)?
        .build_readonly()?;

    TableBuilder::new(context.clone())?
        .add_value("Json", json_table)?
        .add_value("Toml", toml_table)?
        .add_value("Yaml", yaml_table)?
        .build_readonly()
}
