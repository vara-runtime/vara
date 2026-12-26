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

graphics:Clear(clear_colour)
    :SetStrokeStyle(colour.FromHex("#885bb6"), 10)
    :SetFillStyle(colour.FromHex("#b47bd5"))
    :Line(vector.create(128,128),vector.create(384,384))
    :Line(vector.create(384,384),vector.create(384,128))

local image = graphics:ExportImage()

fs.File("demo_scripts/images/skia.png"):Write(image:Encode("PNG"))