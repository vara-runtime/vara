--!strict
local crypto = require("@vara/crypto")

local key = buffer.create(32)

for i = 0,31 do
    buffer.writeu8(key,i,i)
end

local nonce = buffer.create(12)
buffer.writeu32(nonce, 0, 123)
buffer.writeu32(nonce, 4, 456)
buffer.writeu32(nonce, 8, 789)

local message = buffer.fromstring([[Lorem ipsum dolor sit amet, consectetur adipiscing elit. Pellentesque luctus sapien ante, quis gravida sapien molestie vel. Aliquam id velit.]])

local cipher = crypto.Cipher(key, "AES256GCM")

local encrypted = cipher:Encrypt(message,nonce)
print(buffer.tostring(encrypted))

local decrypted = cipher:Decrypt(encrypted, nonce)
print(buffer.tostring(decrypted))