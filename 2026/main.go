package main

import (
	"flag"
	"fmt"

	"github.com/drdaemos/advent-of-code/utils"
)

func main() {
	registry := map[string]func(){
		"day01": func() {
			runRustBin("day01")
		},
	}
	flag.Parse()

	day := flag.Arg(0)

	if _, ok := registry[day]; ok {
		registry[day]()
	} else {
		fmt.Println("Solution not found")
	}
}

func runRustBin(day string) {
	out, _, _ := utils.ExecuteShell(fmt.Sprintf("(cd ../ && cargo run --bin 2026 -- %s)", day))
	fmt.Print(out)
}
