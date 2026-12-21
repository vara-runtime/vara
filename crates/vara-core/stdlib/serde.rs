use std::io::Write;

use mlua::ExternalError;
use mlua::ExternalResult;
use mlua::LuaSerdeExt;
use mlua::serde::DeserializeOptions;
use mlua::serde::SerializeOptions;

use vara_util::table_builder::TableBuilder;

use crate::stdlib::xml;

const LUAU_SERIALISE_OPTION: SerializeOptions = SerializeOptions::new()
    .set_array_metatable(false)
    .serialize_none_to_null(false)
    .serialize_unit_to_null(false);

const LUAU_DESERIALISE_OPTION: DeserializeOptions = DeserializeOptions::new()
    .sort_keys(true)
    .deny_recursive_tables(false)
    .deny_unsupported_types(true);

// encode

fn encode_json(context: &mlua::Lua,(value,pretty): (mlua::Value,Option<bool>)) -> mlua::Result<mlua::Buffer>{
    let pretty = pretty.unwrap_or(false);
    let serialised: serde_json::Value = context.from_value_with(value, LUAU_DESERIALISE_OPTION)?;

    let bytes = if pretty {
        serde_json::to_vec_pretty(&serialised).into_lua_err()?
    } else {
        serde_json::to_vec(&serialised).into_lua_err()?
    };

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

fn encode_csv_headerless(context: &mlua::Lua,tab: mlua::Table) -> mlua::Result<mlua::Buffer>{
    let mut result = Vec::new();
    {
        let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(&mut result);

        for row in tab.sequence_values::<mlua::Table>() {
            let row = row?;
            let mut record = Vec::new();

            for value in row.sequence_values::<mlua::Value>() {
                record.push(value?.to_string()?)
            }

            writer.write_record(&record).into_lua_err()?;
        }

        writer.flush().into_lua_err()?;
    }


    context.create_buffer(result)
}

fn encode_csv(context: &mlua::Lua,(tab,has_headers): (mlua::Table,Option<bool>)) -> mlua::Result<mlua::Buffer>{
    let has_headers = has_headers.unwrap_or(true);

    if has_headers == false {
        return encode_csv_headerless(context, tab);
    }

    let mut result = Vec::new();
    {
        let mut writer = csv::WriterBuilder::new()
        .has_headers(true)
        .from_writer(&mut result);

        let first_row: mlua::Table = tab.get(1)?;
        let mut headers = Vec::new();

        for pair in first_row.pairs::<String,mlua::Value>() {
            let (key,_) = pair?;
            headers.push(key);
        }

        writer.write_record(&headers).into_lua_err()?;

        for row in tab.sequence_values::<mlua::Table>() {
            let row = row?;
            let mut record = Vec::new();

            for header in &headers {
                let value: mlua::Value = row.get(header.as_str())?;

                record.push(value.to_string()?)
            }

            writer.write_record(&record).into_lua_err()?;
        }

        writer.flush().into_lua_err()?;
    }

    context.create_buffer(result)
}

pub fn encode_xml(context: &mlua::Lua, table: mlua::Table) -> mlua::Result<mlua::Buffer> {
    let mut root_element: Option<xml::XmlElement> = None;

    for pair in table.pairs() {
        let (key,value) = pair?;

        if root_element.is_some() {
            return Err("XML must have exactly one root element".into_lua_err())
        }

        root_element = Some(xml::XmlElement::from_luau(key, value)?);
    }

    let element = root_element.ok_or_else(|| "Missing XML root element".into_lua_err())?;
    let bytes = xml::encode_element(&element).map_err(|e| mlua::Error::external(e.to_string()))?;
    context.create_buffer(&bytes)
}   

// decode
fn decode_json(context: &mlua::Lua,value: mlua::Buffer) -> mlua::Result<mlua::Value>{
    let bytes = &value.to_vec();
    let serialised: serde_json::Value = serde_json::from_slice(bytes).into_lua_err()?;
    context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
}

fn decode_toml(context: &mlua::Lua,value: mlua::Buffer) -> mlua::Result<mlua::Value>{
    let bytes = &value.to_vec();
    let Ok(s) = String::from_utf8(bytes.to_vec()) else {
        return Err("TOML must be valid utf8".into_lua_err());
    };

    let serialised: toml::Value = toml::from_str(&s).into_lua_err()?;

    context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
}

fn decode_yaml(context: &mlua::Lua,value: mlua::Buffer) -> mlua::Result<mlua::Value>{
    let bytes = &value.to_vec();
    let serialised: serde_json::Value = serde_saphyr::from_slice(bytes).into_lua_err()?;

    context.to_value_with(&serialised, LUAU_SERIALISE_OPTION)
}

fn decode_csv(context: &mlua::Lua,(data,has_headers): (mlua::Buffer,Option<bool>)) -> mlua::Result<mlua::Table>{

    let has_headers = has_headers.unwrap_or(true);

    let mut reader = csv::ReaderBuilder::new()
        .has_headers(has_headers)
        .from_reader(data.cursor());

    let result = context.create_table()?;
    
    let headers = reader.headers().into_lua_err()?.clone();
    
    for(row_index, record) in reader.records().enumerate() {
        let record = record.into_lua_err()?;
        let row = context.create_table()?;

        if has_headers {
            for(header,value) in headers.iter().zip(record.iter()) {
                row.set(header,value)?;
            }
        } else {
            for value in record.iter() {
                row.push(value)?;
            }
        }

        result.set(row_index + 1, row)?;
    }

    Ok(result)
}

fn decode_xml(context: &mlua::Lua,value: mlua::Buffer) -> mlua::Result<mlua::Value> {
    let element = xml::decode_element(value).map_err(|e| mlua::Error::external(e.to_string()))?;
    let root = context.create_table()?;

    root.set(element.name.clone(), element.to_luau(context)?)?;

    Ok(mlua::Value::Table(root))
}

// compression

fn flate_compress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer>{

    let bytes = &data.to_vec();
    let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(),flate2::Compression::default());
    encoder.write_all(bytes).into_lua_err()?;

    let result_data = encoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn flate_decompress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer> {
    let bytes = &data.to_vec();
    let mut decoder = flate2::write::DeflateDecoder::new(Vec::new());
    decoder.write_all(bytes).into_lua_err()?;

    let result_data = decoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn gzip_compress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer>{

    let bytes = &data.to_vec();
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(),flate2::Compression::default());
    encoder.write_all(bytes).into_lua_err()?;

    let result_data = encoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn gzip_decompress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer> {
    let bytes = &data.to_vec();
    let mut decoder = flate2::write::GzDecoder::new(Vec::new());
    decoder.write_all(bytes).into_lua_err()?;

    let result_data = decoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn zlib_compress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer>{

    let bytes = &data.to_vec();
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(),flate2::Compression::default());
    encoder.write_all(bytes).into_lua_err()?;

    let result_data = encoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn zlib_decompress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer> {
    let bytes = &data.to_vec();
    let mut decoder = flate2::write::ZlibDecoder::new(Vec::new());
    decoder.write_all(bytes).into_lua_err()?;

    let result_data = decoder.finish().into_lua_err()?;

    context.create_buffer(result_data)
}

fn zstd_compress(context: &mlua::Lua, (data,level): (mlua::Buffer,Option<i32>)) -> mlua::Result<mlua::Buffer>{
    let level = level.unwrap_or(zstd::DEFAULT_COMPRESSION_LEVEL);
    let mut cursor = data.cursor();

    let compressed: Vec<u8> = zstd::encode_all(&mut cursor,level).into_lua_err()?;

    context.create_buffer(compressed)
}

fn zstd_decompress(context: &mlua::Lua, data: mlua::Buffer) -> mlua::Result<mlua::Buffer>{
    let mut cursor = data.cursor();

    let compressed: Vec<u8> = zstd::decode_all(&mut cursor).into_lua_err()?;

    context.create_buffer(compressed)
}

pub fn get_module(context: &mlua::Lua) -> mlua::Result<mlua::Table> {

    let json_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_json)?
        .add_function("Decode", decode_json)?
        .build_readonly()?;

    let toml_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_toml)?
        .add_function("Decode", decode_toml)?
        .build_readonly()?;

    let yaml_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_yaml)?
        .add_function("Decode", decode_yaml)?
        .build_readonly()?;

    let csv_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_csv)?
        .add_function("Decode", decode_csv)?
        .build_readonly()?;

    let xml_table = TableBuilder::new(context.clone())?
        .add_function("Encode", encode_xml)?
        .add_function("Decode", decode_xml)?
        .build_readonly()?;

    let flate_table = TableBuilder::new(context.clone())?
        .add_function("Compress", flate_compress)?
        .add_function("Decompress", flate_decompress)?
        .build_readonly()?;

    let gzip_table = TableBuilder::new(context.clone())?
        .add_function("Compress", gzip_compress)?
        .add_function("Decompress", gzip_decompress)?
        .build_readonly()?;

    let zlib_table = TableBuilder::new(context.clone())?
        .add_function("Compress", zlib_compress)?
        .add_function("Decompress", zlib_decompress)?
        .build_readonly()?;

    let zstd_table = TableBuilder::new(context.clone())?
        .add_function("Compress", zstd_compress)?
        .add_function("Decompress", zstd_decompress)?
        .build_readonly()?;


    TableBuilder::new(context.clone())?
        .add_value("Json", json_table)?
        .add_value("Toml", toml_table)?
        .add_value("Yaml", yaml_table)?
        .add_value("Csv", csv_table)?
        .add_value("Xml", xml_table)?
        .add_value("Flate", flate_table)?
        .add_value("Gzip", gzip_table)?
        .add_value("Zlib", zlib_table)?
        .add_value("Zstd", zstd_table)?
        .build_readonly()
}
