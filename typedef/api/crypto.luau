--[=[
    @class crypto

    Inbuilt library for cryptography.
]=]
local module = {}

type HashAlgorithm = "SHA256" | "KECCAK256" | "BLAKE3" 
type CipherAlgorithm = "AES256GCM" | "CHACHA20POLY1305"

--[=[
    @within crypto
    @method Hash
    @param hash_algorithm The hashing algorithm the hash will use
    @return CryptoHash

    Creates a cryptohash object.
]=]
module.Hash = function(hash_algorithm: HashAlgorithm): CryptoHash
    return nil :: unknown
end

--[=[
    @within crypto
    @method Hash
    @param key The key used to encrypt and decrypt data.
    @param algorithm The encryption algorithm used to cipher.
    @return Cipher

    Creates a cryptographic cipher.
]=]
module.Cipher = function(key: buffer,algorithm: CipherAlgorithm): Cipher
    return nil :: unknown
end


--[=[
    @within crypto
    @method Hash
    @param password The inital password.
    @return Password

    Creates a cryptographic password from a given buffer.
]=]
module.Password = function(password: buffer)
    return nil :: unknown
end

--[=[
    @within crypto
    @method RandomFill
    @return The filled buffer

    Fills a buffer with cryptographically secure random bytes.
]=]
module.RandomFill = function(data: buffer,offset: number,length: number): buffer
    return nil :: unknown
end

--[=[
    @class ChaCha20Poly1305

    A lower level ChaCha20Poly1305 encrypt/decrypt scheme.
]=]
module.ChaCha20Poly1305 = {
    --[=[
        @within ChaCha20Poly1305
        @method Encrypt
        @param key The cryptographic key
        @param data The data being encrypted
        @param nonce Number added to make sure data isn't repeated.
        @return Encrypted data

        Encrypts data using ChaCha20Poly1305.
    ]=]
    Encrypt = function(key: buffer,data: buffer,nonce: number): buffer
        
    end,
    
     --[=[
        @within ChaCha20Poly1305
        @method Decrypt
        @param encrypted The data being decrypted
        @return Encrypted data

        Decrypts data that was encrypted using ChaCha20Poly1305.
    ]=]
    Decrypt = function(encrypted: buffer): buffer
        
    end
}

--[=[
    @class AES256GCM

    A lower level AES256GCM encrypt/decrypt scheme.
]=]
module.AES256GCM = {
        
    --[=[
        @within AES256GCM
        @method Encrypt
        @param key The cryptographic key
        @param data The data being encrypted
        @param nonce Number added to make sure data isn't repeated.
        @return Encrypted data

        Encrypts data using AES256GCM.
    ]=]
    Encrypt = function(key: buffer,data: buffer,nonce: number): buffer
        
    end,
    
     --[=[
        @within AES256GCM
        @method Decrypt
        @param encrypted The data being decrypted
        @return Encrypted data

        Decrypts data that was encrypted using AES256GCM.
    ]=]
    Decrypt = function(encrypted: buffer): buffer
        
    end
}


return module
