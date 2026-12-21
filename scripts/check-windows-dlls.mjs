#!/usr/bin/env node
// Checks that the Windows programs of the installer start on a fresh
// Windows: every DLL they import is one Windows has, or one shipped next to
// them (src-tauri/tauri.bundle.windows.conf.json). A missing DLL (the Visual
// C++ runtime, OpenMP's vcomp140.dll…) only shows on a computer without
// Visual Studio, never on the one that builds.
//
//   node scripts/check-windows-dlls.mjs <folder of the shipped DLLs> <exe or dll>…
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { pathToFileURL } from 'node:url'

/** Part of every Windows 10 and 11 the app supports (api-ms-win-*: the system's own API sets). */
const SYSTEM = new Set(
  `advapi32 bcrypt bcryptprimitives cfgmgr32 combase comctl32 comdlg32 crypt32 cryptbase cryptprotect d3d11 d3d12 dbghelp
  dcomp dwmapi dwrite dxcore dxgi gdi32 imm32 iphlpapi kernel32 kernelbase mswsock ncrypt netapi32 normaliz ntdll ole32
  oleaut32 pdh powrprof propsys psapi rpcrt4 secur32 setupapi shcore shell32 shlwapi ucrtbase user32 userenv uxtheme
  version winhttp wininet winmm ws2_32`
    .split(/\s+/)
    .map((name) => `${name}.dll`),
)

/**
 * Needed by one program only, and allowed to be missing: the Vulkan runtime
 * comes with the graphics driver. Without it `pelli-advisor.exe` does not
 * start, and the app starts `pelli-advisor-cpu.exe` instead.
 */
const OPTIONAL = [{ program: /^pelli-advisor(-x86_64-pc-windows-msvc)?\.exe$/i, dll: 'vulkan-1.dll' }]

/** Names of the DLLs a PE file (x64) loads when it starts, in lower case. Delay-loaded ones are left out. */
export function importedDlls(file) {
  const pe = file.readUInt32LE(0x3c)
  if (file.toString('latin1', pe, pe + 4) !== 'PE\0\0') throw new Error('not a PE file')
  const sections = file.readUInt16LE(pe + 6)
  const optional = pe + 24
  if (file.readUInt16LE(optional) !== 0x20b) throw new Error('not a 64-bit PE file')
  const table = optional + file.readUInt16LE(pe + 20)
  const offset = (rva) => {
    for (let i = 0; i < sections; i++) {
      const s = table + i * 40
      const start = file.readUInt32LE(s + 12)
      const size = Math.max(file.readUInt32LE(s + 8), file.readUInt32LE(s + 16))
      if (rva >= start && rva < start + size) return rva - start + file.readUInt32LE(s + 20)
    }
    throw new Error(`address ${rva} outside the sections`)
  }
  // Data directory 1: the import table, 20 bytes a DLL, ended by a null entry.
  const imports = file.readUInt32LE(optional + 112 + 8)
  if (!imports) return []
  const names = []
  for (let at = offset(imports); file.readUInt32LE(at + 12); at += 20) {
    const name = offset(file.readUInt32LE(at + 12))
    names.push(file.toString('latin1', name, file.indexOf(0, name)).toLowerCase())
  }
  return names
}

/** The DLLs of `imports` that neither Windows nor `shipped` (lower case) provides. */
export function missingDlls(program, imports, shipped) {
  return imports.filter(
    (dll) =>
      !SYSTEM.has(dll) &&
      !dll.startsWith('api-ms-win-') &&
      !shipped.includes(dll) &&
      !OPTIONAL.some((o) => o.dll === dll && o.program.test(program)),
  )
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const [folder, ...programs] = process.argv.slice(2)
  if (!folder || !existsSync(folder) || !programs.length) {
    console.error('usage: check-windows-dlls.mjs <folder of the shipped DLLs> <exe or dll>…')
    process.exit(2)
  }
  const shipped = readdirSync(folder)
    .map((f) => f.toLowerCase())
    .filter((f) => f.endsWith('.dll'))
  let failed = false
  for (const file of programs) {
    const program = path.basename(file)
    const imports = importedDlls(readFileSync(file))
    const missing = missingDlls(program, imports, shipped)
    console.log(`${program}: ${imports.join(', ')}`)
    if (missing.length) {
      console.error(`::error::${program} needs ${missing.join(', ')}, which the installer doesn't ship.`)
      failed = true
    }
  }
  process.exit(failed ? 1 : 0)
}
