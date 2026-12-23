--[=[
    @class CryptoHash

    A object representing a cryptographic hash.
]=]
declare extern type CryptoHash with
    function Update(self,data: buffer): CryptoHash
    function Hmac(self,key: buffer,encoding: "BINARY" | "HEX"): buffer
    function Digest(self,encoding: "BINARY" | "HEX"): buffer
end

--[=[
    @class Cipher

    A object representing a cipher.
]=]
declare extern type Cipher with
    function Encrypt(self,data: buffer,nonce: buffer): buffer
    function Decrypt(self,data: buffer,nonce: buffer): buffer
end