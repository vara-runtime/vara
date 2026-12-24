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
    @method HashPassword
    @param password The inital password.
    @param salt Optional unique random data thats mixed in with the hash.
    @return Password

    Hashes a password from a given buffer using argon2id.
]=]
module.HashPassword = function(password: buffer,salt: buffer?): buffer
    return nil :: unknown
end

--[=[
    @within crypto
    @method Hash
    @param password The unverified password.
    @param hash The hashed password.
    @return Password

    Verifies a password using an existing hash using argon2id.
]=]
module.VerifyPassword = function(password: buffer,hash: buffer): boolean
    return nil :: unknown
end

--[=[
    @within crypto
    @method RandomFill
    @return The filled buffer

    Fills a buffer with cryptographically secure random bytes from the operating systems native CSPRNG.
]=]
module.RandomFill = function(data: buffer,offset: number,length: number): ()
    return nil :: unknown
end

return module
