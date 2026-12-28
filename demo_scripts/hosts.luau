--!strict
const colour = require("@vara/colour")
const fs = require("@vara/fs")
const host = require("@vara/host")
const media = require("@vara/media")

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

local test_image = media.Image("demo_scripts/images/monarch.png")

graphics:Clear(clear_colour)
    :SetStrokeStyle(colour.FromHex("#885bb6"), 10)
    :SetFillStyle(colour.FromHex("#b47bd5"))
    :SaveState()
    :ClipRect(vector.create(128, 128), vector.create(384, 384))
    :DrawImage(test_image, vector.zero,vector.create(256,256))
    :RestoreState()

fs.File("demo_scripts/images/skia.png"):Write(graphics:ExportImage():Encode("PNG"))