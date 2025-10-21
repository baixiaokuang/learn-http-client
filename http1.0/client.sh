# GET
# curl http://localhost:18888

# Get with query
# curl -G --data-urlencode "query=hello world" http://localhost:18888

# HEAD
# curl --head http://localhost:18888

# POST
# curl -d "query=hello world" http://localhost:18888

# POST plain/text
# curl -T echo.go -H "Content-Type: text/plain" http://localhost:18888

# POST multipart/form-data
curl -F "name=John Jackson" -F "thumbnail=@icon.png" http://localhost:18888