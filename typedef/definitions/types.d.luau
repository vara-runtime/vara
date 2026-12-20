--[=[
	@class DateTime

    An Object representing a date and time.
    code example:
    ```luau
    local chrono = require("@vara/chrono")

    local timestamp = chrono.FromUniversal({
        Year = 2025,
        Month = 9,
        Day = 10,

        Hour = 18,
        Minute = 20,
        Second = 0,
        Millisecond = 0,
    })

    print(timestamp)
    ```
]=]
declare extern type DateTime with 
    TimeOffset: number
    Year: number
    Month: number
    Day: number
    Hour: number
    Minute: number
    Second: number
    Millisecond: number
    function ToISO8601(self): string
    function ToRFC2822(self): string
    function Humanise(self): string
    function ToZH(self): string
    function ToApacheLog(self): string

    function __tostring(self): string
    function __eq(self,other : DateTime): boolean
    function __le(self,other : DateTime): boolean
    function __lt(self,other : DateTime): boolean
end

type ImageFormat = "PNG" | "JPEG" | "WEBP" | "PNM" | "TIFF" | "BMP" | "QOI" | "HDR" | "EXR"
type ImageResizeFilter = "NEAREST" | "BILINEAR" | "LANCZOS3"

type ImageHdrConfig = 
    {Filter: "REINHARD",
        Exposure: number?
    } 
    | {Filter: "ACES",
        Exposure: number?
    } 
    | {Filter: "HABLE",
        ShoulderStrength: number?,
        LinearStrength: number?,
        LinearAngle: number?,
        ToeStrength: number?,
        ToeNumerator: number?,
        ToeDenominator: number?,

        Exposure: number?,
        WhitePoint: number?
    } 
    | {Filter: "UCHIMURA",
        Contrast: number?,
        LinearSection: number?,
        LinearLength: number?,
        Toe: number?,
        Pedestal: number?,

        Exposure: number?,
        WhitePoint: number?
    }

--[=[
	@class Image

    An Object representing an image.
]=]
declare extern type Image with
    read Data: buffer
    read Width: number
    read Height: number
    Channels: number
    function Encode(self,format : ImageFormat) : buffer
    function Dimensions(self,width: number,height: number) : Image
    function Resize(self,width: number,height: number,filter: ImageResizeFilter?) : Image
    function Flip(self,channel: number?) : Image
    function Flop(self,channel: number?) : Image
    function Greyscale(self) : Image
    function Convolve(self,width : number,height : number,kernel : {number}) : Image
    function Clone(self) : Image    
    function GetPixel(self,x: number,y: number) : Colour4
    function SetPixel(self,x: number,y: number,colour: Colour4)
    function HdrTonemap(self,config: ImageHdrConfig) : Image
    function Add(self,other: Image): Image
    function Subtract(self,other: Image): Image
    function Multiply(self,other: Image): Image
    function Divide(self,other: Image): Image
    function Pow(self,other: number): Image
    function __tostring(self): string
end

type AudioFormat = "WAV" | "FLAC" | "VORBIS"
type AudioResampleFilter = "HERMITE" | "LINEAR" | "LANCZOS3"
type AudioSaturationMode = "TANH" | "ARCTAN"

type AudioCompressConfig = {
    -- Ammount of gain to add before compressing.
    Input : number?,
    -- Ammount of gain to add after compressing.
    Output : number?,
    -- Volume level (in decibels) to start compressing.
    Threshold : number?,
    -- Ammount to compress by as a ratio.
    Ratio : number?,
    -- How long it takes for the compressor to react.
    Attack : number?,
    -- How long it takes for the compressor to decompress.
    Release : number?,
    -- Softens the transition between uncompressed and compressed.
    Knee : number?
}

--[=[
	@class Audio

    An Object representing an audio.
]=]
declare extern type Audio with
    read Data: {buffer}
    read SampleRate: number
    read Frames: number
    read Duration: number
    read Channels: number

    function Encode(self,format: AudioFormat): buffer
    function Clone(self): Audio  
    function Reverse(self): Audio  
    function Amplify(self,decibel: number): Audio  
    function Normalise(self,decibel: number?): Audio  
    function FadeIn(self,duration: number): Audio  
    function FadeOut(self,duration: number): Audio  
    function Trim(self,start: number,stop: number?): Audio      
    function Lowpass(self,frequency: number,q: number?): Audio      
    function Highpass(self,frequency: number,q: number?): Audio      
    function Notch(self,center_hz: number,q: number?): Audio      
    function Resample(self,sample_rate: number,filter: AudioResampleFilter): Audio      
    function Append(self,other: Audio,start: number?,stop: number?,crossfade: number?): Audio 
    function Overlay(self,other: Audio,position: number?,loop : boolean?): Audio 
    function HardClip(self,threshold: number): Audio 
    function SoftClip(self,threshold: number): Audio 
    function Saturate(self,drive: number,mode : AudioSaturationMode?): Audio 
    function Compress(self,config: AudioCompressConfig): Audio 
    function MonoToStereo(self): Audio 

    function __tostring(self): string
end

--[=[
	@class Colour4

    An Object representing a linear rgba colour.
    Colour4 supports HDR, allowing colours channels to be greater than 1.
]=]
declare extern type Colour4 with 
    Red: number
    Green: number
    Blue: number
    Alpha: number

    --[=[
        @within Colour4
        @method ToAnsi
        @return ansi code.

        Returns the true colour ansi code for the corressponding rgb colour.
        the ansi code will be normalised to 0 -> 255.
    ]=]
    function ToAnsi(self): string
    --[=[
        @within Colour4
        @method ToSRGBA
        @return srgba tuple.

        Returns the colour as a tuple of SRGBA values
    ]=]
    function ToSRGBA(self): (number,number,number,number)
    --[=[
        @within Colour4
        @method ToHex
        @return hex string.

        Returns the colour as a hex string
    ]=]
    function ToHex(self): string
    --[=[
        @within Colour4
        @method ToHSVA
        @return hsva tuple.

        Returns the colour as a tuple of HSVA values
    ]=]
    function ToHSVA(self): (number,number,number,number)
    --[=[
        @within Colour4
        @method ToOKLCH
        @return oklch tuple.

        Returns the colour as a tuple of OKLCH values
    ]=]
    function ToOKLCH(self): (number,number,number,number)
    --[=[
        @within Colour4
        @method Luminance
        @return The luminance of the colour.

        Returns the colour as a tuple of OKLCH values
    ]=]
    function Luminance(self): number
    --[=[
        @within Colour4
        @method Greyscale
        @return Itself.

        Converts the colour to greyscale using luminance.
    ]=]
    function Greyscale(self): Colour4
    --[=[
        @within Colour4
        @method Clone
        @return A copy of the Colour4.

        Creates a copy of the existing colour4 object.
    ]=]
    function Clone(self): Colour4
    --[=[
        @within Colour4
        @method Brighten
        @param lightness The ammount to brighten the colour4 by perceptually.
        @return Itself.

        Brightens the colour4 using the OKLAB colour space.
    ]=]
    function Brighten(self,lightness: number): Colour4
    --[=[
        @within Colour4
        @method Darken
        @param lightness The ammount to darken the colour4 by perceptually.
        @return Itself.

        Darkens the colour4 using the OKLAB colour space.
    ]=]
    function Darken(self,lightness: number): Colour4
    --[=[
        @within Colour4
        @method Complement
        @return The complementary colour.

        Finds the colour directly opposite to the base colour on the colour circle.
    ]=]
    function Complement(self): Colour4
    --[=[
        @within Colour4
        @method Triadic
        @return The other 2 triadic colours.

        Finds the exact colours which form a equilateral triangle with the base colour on the colour circle.
    ]=]
    function Triadic(self): (Colour4,Colour4)
    --[=[
        @within Colour4
        @method SplitComplement
        @return The other 2 split complementary colours.

        Finds the colours adjacent to the base colour's complement
    ]=]
    function SplitComplement(self): (Colour4,Colour4)
    --[=[
        @within Colour4
        @method HdrTonemap
        @return Itself.

        Applies a reinhard HDR tonemap filter to normalise colour channels to 0 -> 1.
    ]=]
    function HdrTonemap(self): Colour4
    --[=[
        @within Colour4
        @method Mix
        @param other The colour being mixed in.
        @return Itself.

        Mixes the colour with a target implace, returning itself.
    ]=]
    function Mix(self,other:Colour4,t: number): Colour4
     --[=[
        @within Colour4
        @method OKLCHMix
        @param other The colour being mixed in.
        @return Itself.

        Mixes the colour with a target implace within the OKLCH colour space, returning itself.
    ]=]
    function OKLCHMix(self,other:Colour4,t: number): Colour4
    function __tostring(self): string
    function __add(self,other: Colour4): Colour4
    function __sub(self,other: Colour4): Colour4
    function __mul(self,other: Colour4): Colour4
    function __div(self,other: Colour4): Colour4
    function __eq(self,other: Colour4): boolean
end

--[=[
    @class Clipboard

    An object that accesses the system's clipboard.
]=]
declare extern type Clipboard with
    --[=[
        @within Clipboard
        @method GetText
        @return Text data from the user's clipboard.

        Gets text data from the user's clipboard.
    ]=]
    function GetText(self): string?
    --[=[
        @within Clipboard
        @method SetText
        @param Text The text being added to the clipboard.

        Places text onto the clipboard
    ]=]
    function SetText(self,text: string)
    --[=[
        @within Clipboard
        @method GetImage
        @return Image data from the user's clipboard.

        Gets image data from the clipboard.
    ]=]
    function GetImage(self): Image
    --[=[
        @within Clipboard
        @method SetImage
        @param Image The image being added to the clipboard.

        Places an image onto the clipboard
    ]=]
    function SetImage(self,image: Image)
end

type FfiArg = "int" | "uint" | "char" | "uchar" | "long" | "longlong" | "ulong" | "float" | "double" | "string"
type FfiType = FfiArg | "void"


--[=[
    @class ForeignLibrary

    An object that dynamically accesses a foriegn library via the C ABI.
]=]
declare extern type ForeignLibrary with
    Defined: boolean
    --[=[
        @within ForeignLibrary
        @method Define
        @return Itself.

        Defines a function within the library.
    ]=]
    function Define(self,name: string,args: {FfiArg},returns: FfiType?) : ForeignLibrary
    function __index(self,name: string): unknown
end

--[=[
    @class _RUNTIME

    _RUNTIME global to follow the [_RUNTIME](https://gist.github.com/Bottersnike/001470cbbb0cd63d9790a542ed5be1bf) spec.

    @prop name The name of the runtime, vara.
    @prop version Version information
    @prop url The github repository for vara.
]=]
declare _RUNTIME: {
    read name: "vara",
    read version: {
        display: string
    },

    read url: string
}

--[=[
    @method warn
    prints out a message as a warning.
]=]
declare function warn<T...>(...: T...)