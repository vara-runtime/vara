--!strict
local fs = require("@vara/fs")
local serde = require("@vara/serde")

local sample = fs.File("demo_scripts/serde/example.txt"):Read()
local zstd_compressed = serde.Zstd.Compress(sample,22)
local flate_compressed = serde.Flate.Compress(sample)

local raw_size = buffer.len(sample)
local zstd_compressed_size = buffer.len(zstd_compressed)
local flate_compressed_size = buffer.len(flate_compressed)

print("uncompressed:",raw_size)
print("zstd:",zstd_compressed_size)
print("flate:",flate_compressed_size)
print(("-"):rep(100))
print("zstd:",("%.2f%%"):format((zstd_compressed_size - raw_size) / math.abs(raw_size) * 100))
print("flate:",("%.2f%%"):format((flate_compressed_size - raw_size) / math.abs(raw_size) * 100))
