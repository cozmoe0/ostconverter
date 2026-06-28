# Vendored libpff (static x64, MSVC)

`lib/libpff.lib` is a static archive of the libyal PFF library used to read
.ost/.pst files. It bundles zlib statically. Target: `x86_64-pc-windows-msvc`.

## Provenance
- libpff source: libyal `libpff-alpha-20231205`
  (https://github.com/libyal/libpff/releases/tag/20231205)
- zlib source: madler `zlib-1.3.1` (https://github.com/madler/zlib)

## Rebuild
`build_pff.bat` compiles a fresh `libpff.lib`. It expects, as siblings of the
script's directory, the extracted source trees:

```
<dir>/build_pff.bat
<dir>/libpff-20231205/      # extracted libpff source
<dir>/zlib/                 # zlib *.c, *.h and win32/ copied in
```

It calls VS 2022+ `vcvars64.bat`, compiles all required libyal sub-libraries +
libpff + zlib with `cl /MD /O2`, and archives them with `lib` into
`build64/libpff.lib`. Copy that over `lib/libpff.lib`.

## License
libpff is LGPL-3.0+, zlib uses the zlib license. This archive bundles both.
