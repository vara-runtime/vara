use mlua::ExternalError;
use quick_xml::events::{BytesEnd, BytesStart, BytesText, Event};
use quick_xml::Reader;

#[derive(Debug)]
pub struct XmlElement{
    pub name: String,
    pub attributes: Vec<(String,String)>,
    pub content: Vec<XmlContent>
}

#[derive(Debug)]
pub enum XmlContent{
    Text(String),
    Element(XmlElement)
}

type XmlResult<T> = Result<T,Box<dyn std::error::Error + Send + Sync>>;

fn xml_error(message: &str) -> Box<dyn std::error::Error + Send + Sync> {
    Box::new(std::io::Error::new(
        std::io::ErrorKind::InvalidData, 
        message.to_owned()
    ))
}

fn make_element(event: &BytesStart<'_>) -> XmlResult<XmlElement> {
    let mut element = XmlElement {
        name: event.name().as_ref().to_owned(),
        attributes: Vec::new(),
        content: Vec::new()
    };

    for attribuite in event.attributes().with_checks(true) {
        let attribuite = attribuite?;

        let key = attribuite.key.as_ref().to_owned();
        let value = attribuite.normalized_value(quick_xml::XmlVersion::Implicit1_0)?.into_owned();
        
        element.attributes.push((key,value));
    }

    Ok(element)
}

fn attach_element(stack: &mut Vec::<XmlElement>,root: &mut Option<XmlElement>, element: XmlElement) -> XmlResult<()> {
    if let Some(parent) = stack.last_mut() {
        parent.content.push(XmlContent::Element(element))
    } else if root.is_none() {
        *root = Some(element)
    } else {
        return Err(xml_error("Multiple root elements found"))
    };

    Ok(())
}

fn resolve_reference(reference: &quick_xml::events::BytesRef<'_>) -> XmlResult<String> {
    if let Some(character) = reference.resolve_char_ref()? {
        return Ok(character.to_string());
    }

    let value = match reference.as_ref() {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        _ => return Err(xml_error("Unknown XML entity"))
    };

    Ok(value.to_owned())
}

pub fn decode_element(data: mlua::Buffer) -> XmlResult<XmlElement> {
    const MAX_DEPTH: usize = 256;
    
    let bytes: &[u8] = &data.to_vec();
    let mut reader = Reader::from_reader(bytes);
    reader.config_mut().trim_text(false);

    let mut stack: Vec<XmlElement> = Vec::new();
    let mut root: Option<XmlElement> = None;
    let mut buf = Vec::new();

    loop {
        let event = reader.read_event_into(&mut buf)?;
        match event {
            Event::Start(event) => {
                if stack.len() >= MAX_DEPTH {
                    return Err(xml_error("Max xml depth exceeded"))
                }

                stack.push(make_element(&event)?);
            },
            Event::Empty(event) => {
                let element = make_element(&event)?;
                attach_element(&mut stack, &mut root, element)?;
            },
            Event::Text(event) => {
                if let Some(element) = stack.last_mut() {
                    let text = event.xml_content(quick_xml::XmlVersion::Implicit1_0).into_owned();
                    element.content.push(XmlContent::Text(text));
                }
            },
            Event::CData(event) => {
                if let Some(element) = stack.last_mut() {
                    let text = event.xml_content(quick_xml::XmlVersion::Implicit1_0).into_owned();
                    element.content.push(XmlContent::Text(text));
                }
            },
            Event::GeneralRef(event) => {
                if let Some(element) = stack.last_mut() {
                    let text = resolve_reference(&event)?;
                    element.content.push(XmlContent::Text(text));
                }
            }

            Event::End(_) => {
                let element = stack.pop().ok_or("Unexpected closing element")?;
                attach_element(&mut stack, &mut root, element)?;
            },
            Event::DocType(_) => {
                return Err("DOCTYPE declarations are not supported.".into())
            },
            Event::Eof => break,
            _ => {}
        }

        buf.clear();
    }

    if !stack.is_empty() {
        return Err(xml_error("Unclosed XML elements"));
    }

    root.ok_or_else(|| xml_error("No root element found"))
}

pub fn encode_element(element: &XmlElement) -> XmlResult<Vec<u8>> {
    let mut writer = quick_xml::Writer::new_with_indent(Vec::new(),b' ',2);
    element.encode(&mut writer)?;

    Ok(writer.into_inner())
}

impl XmlElement {
    pub fn to_luau(&self,context: &mlua::Lua) -> mlua::Result<mlua::Value> {
        let has_children = self.content.iter().any(
            |content| matches!(content,XmlContent::Element(_))
        );

        if self.attributes.is_empty() && !has_children {
            let text = self.content.iter()
            .filter_map(|content| match content {
                XmlContent::Text(text) => Some(text.as_str()),
                _ => None
            })
            .collect::<String>();

            return Ok(mlua::Value::String(context.create_string(text)?))
        }

        let table = context.create_table()?;

        for (name,value) in &self.attributes {
            table.set(format!("@{name}"),value.as_str())?
        }

        for content in &self.content {
            match content {
                XmlContent::Text(text) => {
                    if !has_children || !text.trim().is_empty() {
                        let existing: Option<String> = table.get("#text")?;
                        let combined =  existing.unwrap_or_default() + text;

                        table.set("#text", combined)?;
                    }
                }

                XmlContent::Element(child) => {
                    let value = child.to_luau(context)?;

                    match table.get::<mlua::Value>(child.name.as_str())? {
                        mlua::Value::Nil => {
                            table.set(child.name.as_str(),value)?
                        },
                        mlua::Value::Table(existing) => {
                            let index = existing.raw_len() + 1;
                            existing.raw_set(index, value)?;
                        }

                        existing => {
                            let array = context.create_table()?;

                            array.raw_set(1, existing)?;
                            array.raw_set(2, value)?;

                            table.set(child.name.as_str(), array)?;
                        }
                    }
                }
            }
        }

        Ok(mlua::Value::Table(table))
    }

    pub fn from_luau(name: String, value: mlua::Value) -> mlua::Result<Self> {
        let mut element = Self {
            name,
            attributes: Vec::new(),
            content: Vec::new()
        };

        match value {
            mlua::Value::String(value) => {
                element.content.push(XmlContent::Text(
                    value.to_str()?.to_owned()
                ));
            },
            mlua::Value::Integer(value) => {
                element.content.push(XmlContent::Text(
                    value.to_string()
                ));
            },
            mlua::Value::Number(value) => {
                element.content.push(XmlContent::Text(
                    value.to_string()
                ));
            },
            mlua::Value::Boolean(value) => {
                element.content.push(XmlContent::Text(
                    value.to_string()
                ));
            },
            mlua::Value::Table(value) => {
                Self::populate_from_luau(&mut element, &value)?;
            },
            mlua::Value::Nil => {},
            _ => {
                return Err("Unsupported XML value".into_lua_err());
            }
        }
    
        Ok(element)
    }

    fn populate_from_luau(element: &mut XmlElement,table: &mlua::Table) -> mlua::Result<()> {
        for pair in table.pairs::<String,mlua::Value>() {
            let (key,value) = pair?;

            if let Some(attribuite) = key.strip_prefix('@') {
                let value = match value {
                    mlua::Value::String(v) => v.to_str()?.to_owned(),
                    mlua::Value::Integer(v) => v.to_string(),
                    mlua::Value::Number(v) => v.to_string(),
                    mlua::Value::Boolean(v) => v.to_string(),
                    _ => {
                        return Err("Unsupported XML attribuite value".into_lua_err());
                    }
                };

                element.attributes.push((attribuite.to_owned(),value));
            } else if key == "#text" {
                let mlua::Value::String(text) = value else {
                    return Err("#text must be a string".into_lua_err());
                };

                element.content.push(XmlContent::Text(
                    text.to_str()?.to_owned()
                ));
            } else {
                match value {
                    mlua::Value::Table(array) => {
                        for value in array.sequence_values::<mlua::Value>() {
                            let child = Self::from_luau(key.clone(), value?)?;
                            element.content.push(XmlContent::Element(child));
                        }
                    },

                    value => {
                        let child = Self::from_luau(key,value)?;
                        element.content.push(XmlContent::Element(child));
                    }
                }
            }
        }

        Ok(())
    }

    pub fn encode(&self,writer: &mut quick_xml::Writer<Vec<u8>>) -> XmlResult<()> {
        let mut start = BytesStart::new(self.name.as_str());

        for (name,value) in &self.attributes {
            start.push_attribute((name.as_str(),value.as_str()));
        }

        if self.content.is_empty() {
            writer.write_event(Event::Empty(start))?;
            return Ok(());
        }

        writer.write_event(Event::Start(start))?;

        for content in &self.content {
            match content {
                XmlContent::Text(text) => writer.write_event(Event::Text(BytesText::new(text)))?,
                XmlContent::Element(element) => element.encode(writer)?
            };
        }

        writer.write_event(Event::End(BytesEnd::new(self.name.as_str())))?;

        Ok(())
    }
}
