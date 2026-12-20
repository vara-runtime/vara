--!strict
local fs = require("@vara/fs")
local path = require("@vara/path")
local serde = require("@vara/serde")

type entry = {
    is_global: boolean,
    documentation: string
} & {[string]: string}

type json_entry = {
    documentation: string,
    code_sample: string?,
    keys: {[string]: string}?
}

local function parse_entry(name: string,entry: entry,result: {[string]: json_entry})
    local json_entry: json_entry = {} :: json_entry

    json_entry.documentation = entry.documentation

    local keys = {}

    local total = 0

    for i,v in entry do
        if i == "documentation" then continue end
        if i == "is_global" then continue end
        keys[i] = path.WithExt(name,i)
        parse_entry(path.WithExt(name,i), v, result)

        total += 1
    end

    if total > 0 then
        json_entry.keys = keys
    end


    result[name] = json_entry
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