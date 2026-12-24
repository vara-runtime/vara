--!strict
const crypto = require("@vara/crypto")

const password = buffer.fromstring("password123")

const salt = buffer.create(16)
crypto.RandomFill(salt, 0, 16)

const hashed_password = crypto.HashPassword(password,salt)

if crypto.VerifyPassword(password, hashed_password) then
    print("\x1b[32msuccessfully verified password\x1b[0m")
end
