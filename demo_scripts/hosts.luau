const host = require("@vara/host")

local app = host.ApplicationBuilder()
    :SetName("Test Application")
    :SetVersion("v0.1.0")
    :EnableConsoleLog()
    -- :EnableFileLog()
    :Build()

local logger = app:Logger()

app:UiContext():run()


logger:Info("test")