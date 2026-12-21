
--[=[
	@class File

    An Object representing a file.
]=]
declare extern type File with
    read Path: string
    read Size: number
    read Created: DateTime
    read Accessed: DateTime
    read Modified: DateTime
    read Exists: boolean
    read Extension: string

    function Read(self): buffer
    function Write(self,contents : buffer) : File
    function Append(self,contents : buffer) : File
    function Delete(self)
    function Move(self,path: string) : File
    function Copy(self,path: string) : File

    function __tostring(self): string
end

--[=[
	@class Directory

    An Object representing a file directory.
]=]
declare extern type Directory with 
    read Path: string
    read Created: DateTime
    read Accessed: DateTime
    read Modified: DateTime
    read Exists: boolean
    function Make(self) : Directory
    function Move(self,path: string) : Directory
    function Delete(self)
    function Walk(self) : () -> File | Directory

    function __tostring(self): string
end

--[=[
	@class FsObserver

    A object that watches files and directories.
]=]
declare extern type FsObserver with 
    read Path: string
    OnCreated : (paths: {string}) -> ()
    OnModified : (paths: {string}) -> ()
    OnRemoved : (paths: {string}) -> ()

    function Disconnect(self)
end