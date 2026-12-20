--!strict
local chrono = require("@vara/chrono")
local fs = require("@vara/fs")
local path = require("@vara/path")
local serde = require("@vara/serde")

local entry_exclude = {
    is_global = true,
    code_sample = true,
    documentation = true,
    params = true,
    returns = true
}

type entry = {
    is_global: boolean,
    code_sample: string?,
    documentation: string?,
    params: {{name: string}}?,
    returns: {{desc: string}}?
} & {[string]: string}

type json_entry = {
    documentation: string,
    code_sample: string?,
    keys: {[string]: string}?,
    params: {{name: string, documentation: string}}?,
    returns: {string}?
}

local function parse_params(name: string,params: {{name: string}},result: {[string]: json_entry})
    local output = {}
    for i,param_entry in params do
        local data = {}
        data.name = param_entry.name
        data.documentation = `{name}/param/{i - 1}`
        output[#output + 1] = data
    end

    return output
end

local function parse_returns(name: string,returns: {{desc: string}},result: {[string]: json_entry})
    for i,return_entry in returns do
        local data = {} :: json_entry
        data.documentation = return_entry.desc

        print(return_entry)

        result[`{name}/return/{i - 1}`] = data
    end
end

local function parse_entry(name: string,entry: entry,result: {[string]: json_entry})
    local json_entry: json_entry = {} :: json_entry

    json_entry.documentation = entry.documentation or ""
    json_entry.code_sample = entry.code_sample

    local keys = {}
    local total = 0

    for i,v in entry do
        if entry_exclude[i] then continue end
        keys[i] = path.WithExt(name,i)
        parse_entry(path.WithExt(name,i), v, result)

        total += 1
    end

    if total > 0 then
        json_entry.keys = keys
    end

    result[name] = json_entry

    if entry.params ~= nil then
        json_entry.params = parse_params(name, entry.params, result)
    end

    if entry.returns ~= nil then
        parse_returns(name, entry.returns, result)
        json_entry.returns = {}
        for i = 1,#entry.returns do
            table.insert(json_entry.returns :: {string}, `{name}/return/{i}`)
        end
    end
end

local function into_docfile(file: File)
    local source: {[string]: entry} = serde.Toml.Decode(file:Read()) :: {[string]: entry}
    local stem = path.Basename(path.WithExt(file.Path, ""))
    local output = fs.File(`typedef/definitions/{stem}.d.json`)

    local result = {}

    for index,entry in source do
        local name = `@vara/{entry.is_global and "global" or "globaltype"}/{index}`

        parse_entry(name,entry,result)
    end

    output:Write(serde.Json.Encode(result,true))
end

into_docfile(fs.File("scripts/typedef_config/types.toml"))
print("finished")