--!strict
const crypto = require("@vara/crypto")

const password = buffer.fromstring("password123")


const salt = buffer.create(16)
crypto.RandomFill(salt, 0, 16)

const prehashed = buffer.create(buffer.len(password) + buffer.len(salt))

buffer.copy(prehashed, 0, password)
buffer.copy(prehashed, buffer.len(password), salt)

const hashed_password = crypto.HashPassword(prehashed)
print(prehashed)

if crypto.VerifyPassword(prehashed, hashed_password) then
    print("\x1b[32msuccessfully verified password\x1b[0m")
end
