--!strict
local crypto = require("@vara/crypto")

local hash = crypto.Hash("SHA256")
print(hash)