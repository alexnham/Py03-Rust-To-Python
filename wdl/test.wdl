task hello {
  command {
    echo "hello"
  }
}

task world {
  command {
    echo "world"
  }
}

workflow test {
  call hello
}