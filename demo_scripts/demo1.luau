--!strict
local fs = require("@vara/fs")
local serde = require("@vara/serde")

local load = require("./democonfig")
local message = serde.Yaml.Encode(load)
print(message)

local data: typeof(load) = serde.Yaml.Decode(message) :: typeof(load)
print(data.globals.hello)
print(data.globals.testing)

fs.Write("testing.yaml", message)
