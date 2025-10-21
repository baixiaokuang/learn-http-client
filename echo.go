package main

import (
	"fmt"
	"log"
	"net/http"
	"net/http/httputil"
)

func handler(w http.ResponseWriter, r *http.Request) {
	dump, err := httputil.DumpRequest(r, true)
	if err != nil {
		http.Error(w, fmt.Sprint(err), http.StatusInternalServerError)
		return
	}
	fmt.Println(string(dump))
	fmt.Printf("%#+v\n", r.Header)
	fmt.Fprintf(w, "<html><body>Hello world!</body></html>\n")
}

func main() {
	var httpServer http.Server
	http.HandleFunc("/", handler)
	log.Println("Start http listening:18888")
	httpServer.Addr = ":18888"
	// log.Println(httpServer.ListenAndServe())
	httpServer.ListenAndServe()
}
