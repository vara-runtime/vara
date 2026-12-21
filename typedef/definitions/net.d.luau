
--[=[
	@class HttpResponse

    The result of a http request.
]=]
declare extern type HttpResponse with
    read Status: number
    read Body: buffer
    read Ok: boolean
    read Headers: {[string]: string}
    read Url: string
end

type HttpMethod = "GET" | "POST" | "PUT" | "PATCH" | "DELETE" | "HEAD" | "OPTIONS" | "CONNECT" | "TRACE"


--[=[
	@class HttpRequest

    A object that represents a http request.
]=]
declare extern type HttpRequest with
    Method: HttpMethod
    Query: {[string]: string}
    Body: buffer
    Url: string
    function AddQuery(self,key: string,value: string) : HttpRequest
end

--[=[
	@class HttpClient

    A object that sends http requests.
]=]
declare extern type HttpClient with
    Timeout: number
    Headers: {[string]: string}
    function SendAsync(self,request: HttpRequest) : HttpResponse
    function AddHeader(self,key: string,value: string) : HttpClient
    function SetTimeout(self,duration: number) : HttpClient
end