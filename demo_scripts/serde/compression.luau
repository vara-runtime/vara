--!strict
local serde = require("@vara/serde")

local sample = buffer.fromstring("Lorem ipsum dolor sit amet, consectetur adipiscing elit. Phasellus eget tortor vel purus eleifend porta sit amet vitae ex. In.")

local compressed = serde.Deflate.Compress(sample)
local decompressed = serde.Deflate.Decompress(compressed)

print(sample)
print(("-"):rep(100))
print(compressed)
print(("-"):rep(100))
print(decompressed)