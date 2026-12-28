--[=[
    @class ApplicationBuilder

    A object for building application objects.
]=]
declare extern type ApplicationBuilder with
    function SetName(self,name: string): ApplicationBuilder
    function SetVersion(self,version: string): ApplicationBuilder
    function EnableConsoleLog(self): ApplicationBuilder
    function EnableFileLog(self): ApplicationBuilder
    function Build(self): Application
end

--[=[
    @class Application

    A object for managing applications.
]=]
declare extern type Application with
    read Name: string
    read Version: string
    function Logger(self): Logger
    function GfxContext(self,width: number,height: number): GraphicsContext
end


--[=[
    @class Logger

    Logs formatted information to the console and/or a file.
]=]
declare extern type Logger with
    function Debug(self,message: string)      
    function Info(self,message: string)     
    function Warning(self,message: string) 
    function Error(self,message: string)
    function Critical(self,message: string)
end

--[=[
    @class GraphicsContext

    Object for managing graphics using skia.
]=]
declare extern type GraphicsContext with
    function Clear(self,colour: Colour4): GraphicsContext
    
    function Circle(self,position: vector,radius: number): GraphicsContext
    function Rect(self,position: vector,size: vector): GraphicsContext
    function Line(self,position_0: vector,position_1: vector): GraphicsContext
    function DrawImage(self,image: Image,position: vector,size: vector?): GraphicsContext
    function Text(self,text: string,position: vector,font_size: number?): GraphicsContext

    function SaveState(self): GraphicsContext
    function RestoreState(self): GraphicsContext
    
    function ClipRect(self,position: vector, size: vector): GraphicsContext

    function SetStrokeStyle(self,colour: Colour4,stroke_width: number): GraphicsContext
    function SetFillStyle(self,colour: Colour4): GraphicsContext

    function ExportImage(self): Image
end
