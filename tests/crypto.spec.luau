--!strict
const crypto = require("@vara/crypto")
const unit = require("@vara/test/unit")

const module = {}

function module.SHA256()
    local hash_a = crypto.Hash("SHA256")
    hash_a:Update(buffer.fromstring(""))

    local data_a = hash_a:Digest("HEX")

    unit.AssertEquals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",buffer.tostring(data_a))

    local hash_b = crypto.Hash("SHA256")
    hash_b:Update(buffer.fromstring("abc"))

    local data_b = hash_b:Digest("HEX")

    unit.AssertEquals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",buffer.tostring(data_b))

    local hash_c = crypto.Hash("SHA256")
    hash_c:Update(buffer.fromstring("abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"))

    local data_c = hash_c:Digest("HEX")

    unit.AssertEquals("248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",buffer.tostring(data_c))

    local hash_d = crypto.Hash("SHA256")
    hash_d:Update(buffer.fromstring(("a"):rep(1_000_000)))

    local data_d = hash_d:Digest("HEX")

    unit.AssertEquals("cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",buffer.tostring(data_d))

    local hash_e = crypto.Hash("SHA256")
    hash_e:Update(buffer.fromstring(("abcdefghbcdefghicdefghijdefghijkefghijklfghijklmghijklmnhijklmno"):rep(16777216)))

    local data_e = hash_e:Digest("HEX")

    unit.AssertEquals("50e72a0e26442fe2552dc3938ac58658228c0cbfb1d2ca872ae435266fcd055e",buffer.tostring(data_e))
end

function module.IncrementalSHA256()
    local hash_a = crypto.Hash("SHA256")
    hash_a:Update(buffer.fromstring("a"))

    hash_a:Update(buffer.fromstring("bc"))

    local hash_b = crypto.Hash("SHA256")
    hash_b:Update(buffer.fromstring("abc"))

    unit.AssertEquals(buffer.tostring(hash_b:Digest("HEX")), buffer.tostring(hash_a:Digest("HEX")))
end

function module.SHA256Padding()
    local lengths = {
        0, 1, 2, 3,
        54, 55, 56, 57,
        62, 63, 64, 65,
        119, 120, 127, 128, 129,
        191, 192, 193,
        255, 256, 257,
        511, 512, 513
    }

    for _,length in lengths do
        local hash = crypto.Hash("SHA256")
        hash:Update(buffer.fromstring(("a"):rep(length)))

        local result = hash:Digest("HEX")
        unit.AssertEquals(64, buffer.len(result))
    end
end

function module.KECCAK256()
    local hash_a = crypto.Hash("KECCAK256")
    hash_a:Update(buffer.fromstring(""))

    local data_a = hash_a:Digest("HEX")

    unit.AssertEquals("c5d2460186f7233c927e7db2dcc703c0e500b653ca82273b7bfad8045d85a470",buffer.tostring(data_a))
    
    local hash_b = crypto.Hash("KECCAK256")
    hash_b:Update(buffer.fromstring("abc"))

    local data_b = hash_b:Digest("HEX")

    unit.AssertEquals("4e03657aea45a94fc7d47ba826c8d667c0d1e6e33a64a036ec44f58fa12d6c45",buffer.tostring(data_b))
end

function module.BLAKE3()
    local hash_a = crypto.Hash("BLAKE3")
    hash_a:Update(buffer.fromstring(""))

    local data_a = hash_a:Digest("HEX")

    unit.AssertEquals("af1349b9f5f9a1a6a0404dea36dcc9499bcb25c9adc112b7cc9a93cae41f3262",buffer.tostring(data_a))
    
    local hash_b = crypto.Hash("BLAKE3")
    hash_b:Update(buffer.fromstring("abc"))

    local data_b = hash_b:Digest("HEX")

    unit.AssertEquals("6437b3ac38465133ffb63b75273a8db548c558465d79db03fd359c6cd5bd9d85",buffer.tostring(data_b))
end

function module.HMAC()
    local key = buffer.create(20)

    for i = 0,19 do
        buffer.writeu8(key,i,0x0b)
    end

    local message = buffer.fromstring("Hi There")

    local hash = crypto.Hash("SHA256"):Update(message)

    local result = hash:Hmac(key, "HEX")

    unit.AssertEquals("b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7", buffer.tostring(result))

end


return module