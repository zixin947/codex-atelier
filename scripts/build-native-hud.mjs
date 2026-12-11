import { readdirSync, statSync, existsSync, mkdirSync, cpSync } from 'node:fs'
import { spawnSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'
import path from 'node:path'
if (process.platform !== 'darwin') process.exit(0)
const root = fileURLToPath(new URL('../', import.meta.url))
const source = path.join(root, 'vendor/endfield-native/Sources')
const output = path.join(root, 'src-tauri/binaries/hud-native')
const files = readdirSync(source)
  .filter((name) => name.endsWith('.swift'))
  .map((name) => path.join(source, name))
files.push(path.join(root, 'src-tauri/native-hud/AtelierHud.swift'))
mkdirSync(output, { recursive: true })
// 只复制有变化的文件并保留时间戳。每次都重写会让 tauri dev 的文件监视认为
// src-tauri 下的资源变了而重启编译，编译又触发本脚本重写，窗口永远起不来。
const changed = (from, to) => {
  const source = statSync(from)
  if (source.isDirectory() || !existsSync(to)) return true
  const target = statSync(to)
  return source.size !== target.size || Math.abs(source.mtimeMs - target.mtimeMs) >= 1
}
for (const name of ['WorldMap', 'Fonts'])
  cpSync(path.join(root, 'vendor/endfield-native/Resources', name), path.join(output, name), {
    recursive: true,
    preserveTimestamps: true,
    filter: changed,
  })
const library = path.join(output, 'libAtelierHUD.dylib')
if (
  !existsSync(library) ||
  files.some((file) => statSync(file).mtimeMs > statSync(library).mtimeMs)
) {
  const result = spawnSync(
    'xcrun',
    [
      'swiftc',
      '-D',
      'HUD_RELEASE',
      '-swift-version',
      '5',
      '-whole-module-optimization',
      '-O',
      '-parse-as-library',
      '-emit-library',
      '-module-name',
      'AtelierEndfield',
      '-o',
      library,
      ...files,
    ],
    { stdio: 'inherit' },
  )
  if (result.status !== 0) process.exit(result.status ?? 1)
}
