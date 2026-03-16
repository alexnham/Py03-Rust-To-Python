import rust_py_wdl
import os

# Read in WDL
wdl = open("./wdl/test.wdl").read()

print(rust_py_wdl.parse_wdl(wdl))