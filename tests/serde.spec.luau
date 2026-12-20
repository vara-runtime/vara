local serde = require("@vara/serde")
local unit = require("@vara/test/unit")

local module = {}

--// JSON

function module.JsonArray()
    local decoded = {"A","B","C"}
    local encoded = '["A","B","C"]'

    unit.AssertEquals(buffer.tostring(serde.Json.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Json.Decode(buffer.fromstring(encoded)),decoded)
end

function module.JsonObject()
    local A_decoded = {A = 123,B = 456}
    local A_encoded = '{"A":123,"B":456}'

    unit.AssertEquals(buffer.tostring(serde.Json.Encode(A_decoded)),A_encoded)
    unit.AssertTableEquals(serde.Json.Decode(buffer.fromstring(A_encoded)), A_decoded)

    local B_decoded = {}
    local B_encoded = "{}"

    unit.AssertEquals(buffer.tostring(serde.Json.Encode(B_decoded)), B_encoded)
    unit.AssertTableEquals(serde.Json.Decode(buffer.fromstring(B_encoded)), B_decoded)

    local C_decoded = {A = 123,B = {1,2,3}}
    local C_encoded = '{"A":123,"B":[1,2,3]}'

    unit.AssertEquals(buffer.tostring(serde.Json.Encode(C_decoded)), C_encoded)
    unit.AssertTableEquals(serde.Json.Decode(buffer.fromstring(C_encoded)), C_decoded)
end

--// TOML
function module.TomlObject()
    local decoded = {A = 123}
    local encoded = 'A = 123\n'
    
    unit.AssertEquals(buffer.tostring(serde.Toml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Toml.Decode(buffer.fromstring(encoded)), decoded)
end

function module.TomlMixed()
    local decoded = {A = 123,B = {1,2,3}}
    local encoded = 'A = 123\nB = [1, 2, 3]\n'
    
    unit.AssertEquals(buffer.tostring(serde.Toml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Toml.Decode(buffer.fromstring(encoded)), decoded)
end

function module.TomlEmpty()
    local decoded = {}
    local encoded = ''
    
    unit.AssertEquals(buffer.tostring(serde.Toml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Toml.Decode(buffer.fromstring(encoded)), decoded)
end

--// YAML
function module.YamlObject()
    local decoded = {A = 123}
    local encoded = 'A: 123\n'

    unit.AssertEquals(buffer.tostring(serde.Yaml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Yaml.Decode(buffer.fromstring(encoded)), decoded)
end
function module.YamlMixed()
    local decoded = {A = 123,B = {1,2,3}}
    local encoded = [[A: 123
B:
- 1
- 2
- 3
]]

    unit.AssertEquals(buffer.tostring(serde.Yaml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Yaml.Decode(buffer.fromstring(encoded)), decoded)
end

function module.YamlEmpty()
    local decoded = {}
    local encoded = "{}\n"

    unit.AssertEquals(buffer.tostring(serde.Yaml.Encode(decoded)), encoded)
    unit.AssertTableEquals(serde.Yaml.Decode(buffer.fromstring(encoded)), decoded)
end

--// CSV
function module.CsvHeaders()
    local encoded = [[
one,three,two
a,123,b
c,456,d
]]
    local decoded = {
        {one = "a",two ="b",three = "123"},
        {one = "c",two = "d",three = "456"}
    }

    unit.AssertEquals(buffer.tostring(serde.Csv.Encode(decoded,true)), encoded)
    unit.AssertTableEquals(serde.Csv.Decode(buffer.fromstring(encoded),true), decoded)
end

function module.CsvHeaderless()
    local encoded = "a,b,123\nc,d,456\n"
    local decoded = {
        {"a","b","123"},
        {"c","d","456"}
    }

    unit.AssertEquals(buffer.tostring(serde.Csv.Encode(decoded,false)), encoded)
    unit.AssertTableEquals(serde.Csv.Decode(buffer.fromstring(encoded),false), decoded)
end

--// XML

function module.XML()
    local encoded_A = [[<testing>
  <foo>hello</foo>
  <bar>world</bar>
</testing>]]

    local decoded_A = {
        testing = {
            foo = "hello",
            bar = "world"
        }
    }

    unit.AssertTableEquals(serde.Xml.Decode(buffer.fromstring(encoded_A)), decoded_A)

    local encoded_B = [[<testing>
  <foo>hello</foo>
  <foo>world</foo>
</testing>]]

    local decoded_B = {
        testing = {
            foo = {
                "hello",
                "world"
            },
        }
    }

    unit.AssertTableEquals(serde.Xml.Decode(buffer.fromstring(encoded_B)), decoded_B)
end

function module.XMLAttribuites()
    local encoded = [[<player id="123" active="true">
  <name>Testing</name>
  <level>15</level>
</player>]]
    local decoded = {
        player = {
            ["@id"] = "123",
            ["@active"] = "true",
            name = "Testing",
            level = "15"
        }
    }

    unit.AssertTableEquals(serde.Xml.Decode(buffer.fromstring(encoded)), decoded)
end



return module