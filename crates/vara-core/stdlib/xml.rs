use std::io::Cursor;

use quick_xml::events::Event;
use quick_xml::Reader;
use quick_xml::escape::unescape;


#[derive(Debug)]
pub struct XmlElement{
    pub name: String,
    pub attribuites: Vec<(String,String)>,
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

fn make_element(event: &quick_xml::events::BytesStart<'_>) -> XmlResult<XmlElement> {
    let mut element = XmlElement {
        name: event.name().as_ref().to_owned(),
        attribuites: Vec::new(),
        content: Vec::new()
    };

    for attribuite in event.attributes().with_checks(true) {
        let attribuite = attribuite?;

        let key = attribuite.key.as_ref().to_owned();
        let value = attribuite.normalized_value(quick_xml::XmlVersion::Implicit1_0)?.into_owned();
        
        element.attribuites.push((key,value));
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
        let event = reader.read_event_into(&mut buf);
        match reader.read_event()? {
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
