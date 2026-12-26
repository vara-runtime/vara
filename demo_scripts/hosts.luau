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

graphics:SetStrokeStyle(colour.FromHex("#885bb6"), 5)
graphics:SetFillStyle(colour.FromHex("#b47bd5"))

graphics:FillCircle(vector.create(256,256), 128)
graphics:StrokeCircle(vector.create(256,256), 128)

local image = graphics:ExportImage()

fs.File("demo_scripts/images/skia.png"):Write(image:Encode("PNG"))