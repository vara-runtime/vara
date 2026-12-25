--!strict
const colour = require("@vara/colour")
const fs = require("@vara/fs")
const host = require("@vara/host")

local app = host.ApplicationBuilder()
    :SetName("Test Application")
    :SetVersion("v0.1.0")
    :EnableConsoleLog()
    -- :EnableFileLog()
    :Build()

local logger = app:Logger()

logger:Info("test")

local graphics = app:GfxContext(512,512)

local clear_colour = colour.FromHex("#6495ED")

graphics:Clear(colour.FromHex("#6495ED"))
local image = graphics:ExportImage()

print(clear_colour)
print(image:GetPixel(1,1))

fs.File("demo_scripts/images/skia.png"):Write(image:Encode("PNG"))