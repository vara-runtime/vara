--[=[
	@class serde
	Built in library for serialising and deserialising data.

	### example usage
	```luau
	local serde = require("@vara/serde")

	local message = serde.Json.Encode({ hello = "world", testing = 123 })
	print(message)

	local data : { hello: string, testing: number } = serde.Decode("JSON",message)
	print(data.hello)
	print(data.testing)
	```
]=]
const module = {}

--[=[
	@class serdeJson
	serde namespace for json encoding and decoding
]=]
module.Json = {
	--[=[
		@within serde
		@method Encode
		@param data The data being encoded.
		@param pretty Whether the output should be pretty.
		@tag must_use
		@return buffer
		
		Encodes the data provided into JSON.
	]=]
	Encode = function(data: unknown,pretty: boolean?): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param message The message being sent to stdout.
		@tag must_use
		@return unknown
		
		Decode the data provided from JSON into luau values.
	]=]
	Decode = function(data: buffer): unknown
		return nil :: unknown
	end
}
--[=[
	@class serdeToml
	serde namespace for TOML encoding and decoding
]=]
module.Toml = {
	--[=[
		@within serde
		@method Encode
		@param data The data being encoded.
		@tag must_use
		@return buffer
		
		Encodes the data provided into TOML.
	]=]
	Encode = function(data: unknown): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param message The message being sent to stdout.
		@tag must_use
		@return unknown
		
		Decode the data provided from TOML into luau values.
	]=]
	Decode = function(data: buffer): unknown
		return nil :: unknown
	end
}

--[=[
	@class serdeYaml
	serde namespace for YAML encoding and decoding
]=]
module.Yaml = {
	--[=[
		@within serde
		@method Encode
		@param data The data being encoded.
		@tag must_use
		@return buffer
		
		Encodes the data provided into YAML.
	]=]
	Encode = function(data: unknown): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decoded.
		@tag must_use
		@return unknown
		
		Decode the data provided from YAML into luau values.
	]=]
	Decode = function(data: buffer): unknown
		return nil :: unknown
	end
}

--[=[
	@class serdeCsv
	serde namespace for CSV encoding and decoding
]=]
module.Csv = {
	--[=[
		@within serde
		@method Encode
		@param data The data being encoded.
		@param has_headers Whether the csv data is expected to have headers.
		@tag must_use
		@return buffer
		
		Encodes the data provided into CSV.
	]=]
	Encode = function(data: {{string} | {[string]: string}},has_headers: boolean?): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decoded.
		@param has_headers Whether the csv data is expected to have headers.
		@tag must_use
		@return unknown
		
		Decode the data provided from CSV into luau values.
	]=]
	Decode = function(data: buffer,has_headers: boolean?): {{string} | {[string]: string}}
		return nil :: unknown
	end
}

--[=[
	@class serdeXml
	serde namespace for XML encoding and decoding
]=]
module.Xml = {
	--[=[
		@within serde
		@method Encode
		@param data The data being encoded.
		@tag must_use
		@return buffer
		
		Encodes the data provided into XML.
	]=]
	Encode = function(data: unknown): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decoded.
		@tag must_use
		@return unknown
		
		Decode the data provided from XML into luau values.
	]=]
	Decode = function(data: buffer): unknown
		return nil :: unknown
	end
}

--[=[
	@class serdeFlate
	serde namespace for compression and decompression using the FLATE algorithms.
]=]
module.Flate = {
	--[=[
		@within serde
		@method Compress
		@param data The data being compressed.
		@tag must_use
		@return The decompressed data.
		
		Compresses the data using DEFLATE.
	]=]
	Compress = function(data: buffer): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decompressed.
		@tag must_use
		@return The decompressed data.
		
		Decompresses data that was compressed using INFLATE.
	]=]
	Decompress = function(data: buffer): buffer
		return nil :: unknown
	end
}

--[=[
	@class serdeGzip
	serde namespace for compression and decompression using the gzip algorithm.
]=]
module.Gzip = {
	--[=[
		@within serde
		@method Compress
		@param data The data being compressed.
		@tag must_use
		@return The decompressed data.
		
		Compresses the data using gzip.
	]=]
	Compress = function(data: buffer): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decompressed.
		@tag must_use
		@return The decompressed data.
		
		Decompresses data that was compressed using gzip.
	]=]
	Decompress = function(data: buffer): buffer
		return nil :: unknown
	end
}

--[=[
	@class serdeZlib
	serde namespace for compression and decompression using the zlib algorithm.
]=]
module.Zlib = {
	--[=[
		@within serde
		@method Compress
		@param data The data being compressed.
		@tag must_use
		@return The decompressed data.
		
		Compresses the data using zlib.
	]=]
	Compress = function(data: buffer): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decompressed.
		@tag must_use
		@return The decompressed data.
		
		Decompresses data that was compressed using zlib.
	]=]
	Decompress = function(data: buffer): buffer
		return nil :: unknown
	end
}

--[=[
	@class serdeZstd
	serde namespace for compression and decompression using the zstd algorithm.
]=]
module.Zstd = {
	--[=[
		@within serde
		@method Compress
		@param data The data being compressed.
		@param level The level of compression from 1 - 22, default = 3.
		@tag must_use
		@return The decompressed data.
		
		Compresses the data using zstd.
	]=]
	Compress = function(data: buffer,level: number?): buffer
		return nil :: unknown
	end,
	--[=[
		@within serde
		@method Decode
		@param data The data being decompressed.
		@tag must_use
		@return The decompressed data.
		
		Decompresses data that was compressed using zstd.
	]=]
	Decompress = function(data: buffer): buffer
		return nil :: unknown
	end
}

return module
