--!strict
const crypto = require("@vara/crypto")

const password = buffer.fromstring("password123")
const hashed_password = crypto.HashPassword(password)

if crypto.VerifyPassword(password, hashed_password) then
    print("\x1b[32msuccessfully verified password\x1b[0m")
end
