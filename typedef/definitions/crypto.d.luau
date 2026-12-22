--[=[
    @class CryptoHash

    A object representing a cryptographic hash.
]=]
declare extern type CryptoHash with
    function Update(self,data: buffer): CryptoHash
    function Digest(self,encoding: "BINARY" | "HEX"): buffer
end

--[=[
    @class Cipher

    A object representing a cipher.
]=]
declare extern type Cipher with

end