--!strict
const crypto = require("@vara/crypto")
const unit = require("@vara/test/unit")

const module = {}

function module.SHA256()
    local hash_a = crypto.Hash("SHA256")
    hash_a:Update(buffer.fromstring(""))

    local data_a = hash_a:Digest("HEX")

    print(data_a)

    unit.AssertEquals("e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",buffer.tostring(data_a))

    local hash_b = crypto.Hash("SHA256")
    hash_b:Update(buffer.fromstring("abc"))

    local data_b = hash_b:Digest("HEX")

    unit.AssertEquals("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",buffer.tostring(data_b))

end

function module.SHA3()
    
end

function module.KECCAK256()
    
end

return module