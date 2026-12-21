--!strict
local serde = require("@vara/serde")

local sample = buffer.fromstring("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque vel faucibus ligula. Vestibulum fringilla dui sit amet euismod faucibus. Fusce.")

local compressed = serde.Deflate.Compress(sample)

print(compressed)