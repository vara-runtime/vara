--!strict
local fs = require("@vara/fs")
local host = require("@vara/host")
local path = require("@vara/path")
local serde = require("@vara/serde")


local app = host.ApplicationBuilder()
    :EnableConsoleLog()
    :Build()

local logger = app:Logger()

type config = {
    global: {entry},
    userdata: {entry},
    alias: string
}

type entry_param = {["@name"]: string,["#text"]: string}
type entry_returns = {["#text"]: string}

type entry = {
    ["@name"]: string,
    ["#text"]: string,
    code_sample: string?,
    param: {entry_param}?,
    returns: {entry_returns}?,
    key: {entry}?,
    learn_more_link: string?
}

type json_entry = {
    documentation: string,
    code_sample: string?,
    keys: {[string]: string}?,
    params: {{name: string, documentation: string}}?,
    returns: {string}?,
    learn_more_link: string?
}
local function trim(str: string): string
    return str:match("^%s*(.-)%s*$") :: string
end

local function parse_returns(name: string,returns: {entry_returns},result: {[string]: json_entry}): {string}
    if typeof(returns) == "string" then
        local param = returns :: string
            
        result[`{name}/return/0`] = {
            documentation = param
        }

        return {`{name}/return/{0}`}
    end

    local output = {}

    for i = 1,#returns do
        local param = returns[i]

        table.insert(output,`{name}/return/{0}`)
        
        if param["#text"] == nil then continue end

        result[`{name}/return/{i - 1}`] = {
            documentation = param["#text"]
        }

    end

    return output
end

local function parse_params(name: string,params: {entry_param},result: {[string]: json_entry}): {{name: string, documentation: string}}
    local output = {}

    if #params == 0 then
        local param = params :: entry_param
        local data = {} 
        data.name = param["@name"]
        data.documentation = `{name}/param/{0}`

        
        if param["#text"] ~= nil then
            result[`{name}/param/0`] = {
                documentation = param["#text"]
            }
        end

        return {data}
    end

    for i = 1,#params do
        local param = params[i]
        local data = {} :: {name: string, documentation: string}
        data.name = param["@name"]
        data.documentation = `{name}/param/{i - 1}`

        table.insert(output,data)
        
        if param["#text"] == nil then continue end

        result[`{name}/param/{i - 1}`] = {
            documentation = param["#text"]
        }

    end

    return output
end

local function parse_entry(name: string, entry: entry, result: {[string]: json_entry})
    local data = {} :: json_entry
    data.code_sample = if entry.code_sample ~= nil then trim(entry.code_sample) else ""

    data.documentation = trim(entry["#text"])
    data.learn_more_link = entry.learn_more_link

    if entry.key ~= nil then
        local keys = {}

        if #entry.key == 0 then
            local key_entry = entry.key :: entry
            local key_name = key_entry["@name"]
            local index = `{name}.{key_name}`

            keys[key_name] = index
            parse_entry(index, key_entry, result)
        else
            for i,key_entry in entry.key do
                local key_name = key_entry["@name"]
                local index = `{name}.{key_name}`

                keys[key_name] = index
                parse_entry(index, key_entry, result)
            end
        end
        data.keys = keys
    end

    if entry.param ~= nil then 
        data.params = parse_params(name, entry.param, result)
    end

    if entry.returns ~= nil then 
        data.returns = parse_returns(name, entry.returns, result)
    end
    
    result[name] = data
end

local function into_docfile(file: File)
    local source = serde.Xml.Decode(file:Read()) :: {config: config}

    local stem = path.Basename(path.WithExt(file.Path, ""))
    local output = fs.File(`typedef/definitions/{stem}.d.json`)

    local alias = source.config.alias

    local result = {}

    if source.config.global then
        for _,entry in source.config.global do
            local name = `@{alias}/global/{entry["@name"]}`
            parse_entry(name, entry, result)
        end
    end

    if source.config.userdata then
        if #source.config.userdata == 0 then 
            local entry = source.config.userdata :: entry
            local name = `@{alias}/globaltype/{entry["@name"]}`
            parse_entry(name, entry, result)
        else
            for _,entry in source.config.userdata do
                local name = `@{alias}/globaltype/{entry["@name"]}`
                parse_entry(name, entry, result)
            end
        end
    end

    output:Write(serde.Json.Encode(result,true))
end

for file in fs.Directory("scripts/typedef_config"):Walk() do
    if typeof(file) ~= "File" then continue end
    into_docfile(file)

    logger:Info(`\x1b[32m{file.Path}\x1b[0m`)
end

logger:Info("\x1b[32mfinished\x1b[0m")