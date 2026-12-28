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

local clear_colour = colour.FromHex("#1C1C1C")

graphics:Clear(clear_colour)
    :SetStrokeStyle(colour.FromHex("#909090"), 2)
    :SetFillStyle(colour.FromHex("#EAEAEA"))
    :Text("hello world",vector.create(120, 266),60)

fs.File("demo_scripts/images/skia.png"):Write(graphics:ExportImage():Encode("PNG"))