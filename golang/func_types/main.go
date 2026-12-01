package main

import "fmt"

/*
func main() {
	http.HandleFunc("/", HelloWorld)
	http.ListenAndServe(":8080", nil)

}
// Any function that matches the following signature can be treated as an `http.Handler`
// because `HandlerFunc` implements the `ServeHTTP` method
func HelloWorld(rw http.ResponseWriter, r *http.Request) {
	fmt.Fprintln(rw, "hello world abc")
}
*/

type MapperFunc func(int) int

func (mf MapperFunc) Map(v int) int {
	return mf(v)
}

func doubleTheValue(v int) int {
	return v * 2
}

func main() {
	res := MapperFunc(doubleTheValue).Map(3)
	fmt.Println(res)
}

// type Resource interface {
// 	GetName() string
// }

// type Book struct {
// 	Name   string
// 	Id     string
// 	Author string
// }

// func (b Book) GetName() string {
// 	return b.Name
// }

// type Magazine struct {
// 	Name      string
// 	Id        string
// 	Publisher string
// }

// func (m Magazine) GetName() string {
// 	return m.Name
// }

// type SearchFunc func([]Resource) []Resource

// func (sf SearchFunc) search(k string, r []Resource) []Resource {
// 	return sf(k, r)
// }

// func searchResourcesByName(key string, rs []Resource) []Resource {
// 	var res []Resource
// 	for _, r := range rs {
// 		if r.Name == key {
// 			append(res, r)
// 		}
// 	}
// 	return res
// }

// func main() {
// 	book := Book{Id: "b", Name: "book1", Author: "author1"}
// 	magz := Magazine{Id: "m", Name: "magz1", Publisher: "publisher1"}

// }
