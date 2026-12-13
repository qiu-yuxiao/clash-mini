import { execSync } from 'child_process'
import { createHash } from 'crypto'
import fs from 'fs'
import fsp from 'fs/promises'
import path from 'path'
import zlib from 'zlib'

import AdmZip from 'adm-zip'
import { HttpsProxyAgent } from 'https-proxy-agent'
import fetch from 'node-fetch'
import { extract } from 'tar'

import { log_debug, log_error, log_info, log_success } from './utils.mjs'

/**
 * Prebuild script with optimization features:
 * 1. Skip downloading mihomo core if it already exists (unless --force is used)
 * 2. Cache version information for 1 hour to avoid repeated version checks
 * 3. Use file hash to detect changes and skip unnecessary chmod/copy operations
 * 4. Use --force or -f flag to force re-download and update all resources
 *
 */

const cwd = process.cwd()
const TEMP_DIR = path.join(cwd, 'node_modules/.verge')
const FORCE = process.argv.includes('--force') || process.argv.includes('-f')
const VERSION_CACHE_FILE = path.join(TEMP_DIR, '.version_cache.json')
const HASH_CACHE_FILE = path.join(TEMP_DIR, '.hash_cache.json')

// Windows x64 only — the project no longer targets other platforms/architectures.
const PLATFORM_MAP = {
  'x86_64-pc-windows-msvc': 'win32',
}
const ARCH_MAP = {
  'x86_64-pc-windows-msvc': 'x64',
}

const arg1 = process.argv.slice(2)[0]
const arg2 = process.argv.slice(2)[1]
const target = arg1 === '--force' || arg1 === '-f' ? arg2 : arg1
if (target && !PLATFORM_MAP[target]) {
  throw new Error(
    `unsupported target "${target}" — only x86_64-pc-windows-msvc is supported`,
  )
}
const { platform, arch } = target
  ? { platform: PLATFORM_MAP[target], arch: ARCH_MAP[target] }
  : process

const SIDECAR_HOST = target
  ? target
  : execSync('rustc -vV')
      .toString()
      .match(/(?<=host: ).+(?=\s*)/g)[0]

const RESOURCES_DIR = path.join(cwd, 'src-tauri', 'resources')
const SIDECAR_DIR = path.join(cwd, 'src-tauri', 'sidecar')
// Windows ships the service binaries as resources next to the app.
const SERVICE_DIR = RESOURCES_DIR

// =======================
// Version Cache
// =======================
async function loadVersionCache() {
  try {
    if (fs.existsSync(VERSION_CACHE_FILE)) {
      const data = await fsp.readFile(VERSION_CACHE_FILE, 'utf-8')
      return JSON.parse(data)
    }
  } catch (err) {
    log_debug('Failed to load version cache:', err.message)
  }
  return {}
}
async function saveVersionCache(cache) {
  try {
    await fsp.mkdir(TEMP_DIR, { recursive: true })
    await fsp.writeFile(VERSION_CACHE_FILE, JSON.stringify(cache, null, 2))
    log_debug('Version cache saved')
  } catch (err) {
    log_debug('Failed to save version cache:', err.message)
  }
}
async function getCachedVersion(key) {
  const cache = await loadVersionCache()
  const cached = cache[key]
  if (cached && Date.now() - cached.timestamp < 3600000) {
    log_info(`Using cached version for ${key}: ${cached.version}`)
    return cached.version
  }
  return null
}
async function setCachedVersion(key, version) {
  const cache = await loadVersionCache()
  cache[key] = { version, timestamp: Date.now() }
  await saveVersionCache(cache)
}

// =======================
// Hash Cache & File Hash
// =======================
async function calculateFileHash(filePath) {
  try {
    const fileBuffer = await fsp.readFile(filePath)
    const hashSum = createHash('sha256')
    hashSum.update(fileBuffer)
    return hashSum.digest('hex')
  } catch (ignoreErr) {
    return null
  }
}
async function loadHashCache() {
  try {
    if (fs.existsSync(HASH_CACHE_FILE)) {
      const data = await fsp.readFile(HASH_CACHE_FILE, 'utf-8')
      return JSON.parse(data)
    }
  } catch (err) {
    log_debug('Failed to load hash cache:', err.message)
  }
  return {}
}
async function saveHashCache(cache) {
  try {
    await fsp.mkdir(TEMP_DIR, { recursive: true })
    await fsp.writeFile(HASH_CACHE_FILE, JSON.stringify(cache, null, 2))
    log_debug('Hash cache saved')
  } catch (err) {
    log_debug('Failed to save hash cache:', err.message)
  }
}
async function hasFileChanged(filePath, targetPath) {
  if (FORCE) return true
  if (!fs.existsSync(targetPath)) return true
  const hashCache = await loadHashCache()
  const sourceHash = await calculateFileHash(filePath)
  const targetHash = await calculateFileHash(targetPath)
  if (!sourceHash || !targetHash) return true
  const cacheKey = targetPath
  const cachedHash = hashCache[cacheKey]
  if (cachedHash === sourceHash && sourceHash === targetHash) {
    return false
  }
  return true
}
async function updateHashCache(targetPath) {
  const hashCache = await loadHashCache()
  const hash = await calculateFileHash(targetPath)
  if (hash) {
    hashCache[targetPath] = hash
    await saveHashCache(hashCache)
  }
}

// =======================
// Meta maps
// =======================
const META_VERSION_URL =
  'https://github.com/MetaCubeX/mihomo/releases/latest/download/version.txt'
const META_URL_PREFIX = `https://github.com/MetaCubeX/mihomo/releases/download`
const PINNED_META_VERSION = 'v1.19.33'
const PINNED_SERVICE_VERSION = 'v2.3.3'
const ALLOW_UNPINNED_PREBUILD = process.env.ALLOW_UNPINNED_PREBUILD === '1'

// 官方 Release 产物 SHA-256 锁定表（P1-1）：严禁未校验的可执行二进制进入构建
const PINNED_SHA256 = {
  'mihomo-windows-amd64-v2-v1.19.33.zip':
    'e997417c2d50c45c314448e4749c52b912323f493f2580e475af7f9bda3dbf64',
  'clash-verge-service-ipc-v2.3.3-x86_64-pc-windows-msvc.zip':
    '55a4f48c61c9800573ea893b9098e7780c269a3fae804776338d96e91500fd2d',
  'enableLoopback.exe':
    'f0c328376bd5ae0ef3b0eb19ac1f343c24a9abfe7bc1008d3b2f6ef3573d04d1',
  'NSIS_Simple_Service_Plugin_Unicode_1.30.zip':
    '58a58f257fc5906e3a0215f67ae7a72f468a8d7d7d3019065423eb704fbfaf66',
}

function requirePinnedSha256(assetName) {
  const digest = PINNED_SHA256[assetName]
  if (digest) return digest
  if (ALLOW_UNPINNED_PREBUILD) return null
  throw new Error(
    `Missing pinned SHA-256 for "${assetName}". Update PINNED_SHA256 or set ALLOW_UNPINNED_PREBUILD=1 intentionally.`,
  )
}

function verifyBufferSha256(buf, expectedHex, label) {
  const actualHex = createHash('sha256').update(buf).digest('hex')
  if (actualHex !== expectedHex.toLowerCase()) {
    throw new Error(
      `SHA-256 mismatch for ${label}: expected ${expectedHex}, got ${actualHex}`,
    )
  }
  log_success(`SHA-256 verified: ${label}`)
}

let META_VERSION

const META_MAP = {
  'win32-x64': 'mihomo-windows-amd64-v2',
}

async function getLatestReleaseVersion() {
  if (!ALLOW_UNPINNED_PREBUILD) {
    META_VERSION = PINNED_META_VERSION
    log_info(`Using pinned mihomo version: ${META_VERSION}`)
    return
  }
  if (!FORCE) {
    const cached = await getCachedVersion('META_VERSION')
    if (cached) {
      META_VERSION = cached
      return
    }
  }
  const options = {}
  const httpProxy =
    process.env.HTTP_PROXY ||
    process.env.http_proxy ||
    process.env.HTTPS_PROXY ||
    process.env.https_proxy
  if (httpProxy) options.agent = new HttpsProxyAgent(httpProxy)

  try {
    const response = await fetch(META_VERSION_URL, {
      ...options,
      method: 'GET',
    })
    if (!response.ok)
      throw new Error(`Failed to fetch ${META_VERSION_URL}: ${response.status}`)
    META_VERSION = (await response.text()).trim()
    log_info(`Latest release version: ${META_VERSION}`)
    await setCachedVersion('META_VERSION', META_VERSION)
  } catch (err) {
    log_error('Error fetching latest release version:', err.message)
    process.exit(1)
  }
}

// =======================
// Validate availability
// =======================
if (!META_MAP[`${platform}-${arch}`]) {
  throw new Error(
    `unsupported host "${platform}-${arch}" — only win32-x64 (Windows x64) is supported`,
  )
}

// =======================
// Build meta objects
// =======================
function clashMeta() {
  const name = META_MAP[`${platform}-${arch}`]
  return {
    name: 'mini-mihomo',
    targetFile: `mini-mihomo-${SIDECAR_HOST}.exe`,
    exeFile: `${name}.exe`,
    zipFile: `${name}-${META_VERSION}.zip`,
    downloadURL: `${META_URL_PREFIX}/${META_VERSION}/${name}-${META_VERSION}.zip`,
  }
}

// =======================
// download helper (Enhanced: status + magic bytes)
// =======================
async function downloadFile(url, outPath, expectedSha256 = null) {
  const options = {}
  const httpProxy =
    process.env.HTTP_PROXY ||
    process.env.http_proxy ||
    process.env.HTTPS_PROXY ||
    process.env.https_proxy
  if (httpProxy) options.agent = new HttpsProxyAgent(httpProxy)

  const response = await fetch(url, {
    ...options,
    method: 'GET',
    headers: { 'Content-Type': 'application/octet-stream' },
  })
  if (!response.ok) {
    const body = await response.text().catch(() => '')
    // 失败响应体写到 .error 文件便于排查，绝不写入目标文件：
    // 否则残留的非空垃圾文件会被后续构建当作有效文件而跳过下载
    await fsp.mkdir(path.dirname(outPath), { recursive: true })
    await fsp.writeFile(`${outPath}.error`, body)
    throw new Error(`Failed to download ${url}: status ${response.status}`)
  }

  const buf = Buffer.from(await response.arrayBuffer())

  // Simple magic bytes check
  if (url.endsWith('.gz') || url.endsWith('.tgz')) {
    if (!(buf[0] === 0x1f && buf[1] === 0x8b)) {
      throw new Error(
        `Downloaded file for ${url} is not a valid gzip (magic mismatch).`,
      )
    }
  } else if (url.endsWith('.zip')) {
    if (!(buf[0] === 0x50 && buf[1] === 0x4b)) {
      throw new Error(
        `Downloaded file for ${url} is not a valid zip (magic mismatch).`,
      )
    }
  }

  if (expectedSha256) {
    verifyBufferSha256(buf, expectedSha256, path.basename(outPath))
  }

  // 先写临时文件、校验通过后再替换目标文件，避免中途失败留下半截文件
  await fsp.mkdir(path.dirname(outPath), { recursive: true })
  const tmpPath = `${outPath}.tmp`
  await fsp.writeFile(tmpPath, buf)
  await fsp.rename(tmpPath, outPath)
  log_success(`download finished: ${url}`)
}

// =======================
// resolveSidecar (Supports zip / tgz / gz)
// =======================
async function resolveSidecar(binInfo) {
  const { name, targetFile, zipFile, exeFile, downloadURL } = binInfo
  const sidecarPath = path.join(SIDECAR_DIR, targetFile)
  await fsp.mkdir(SIDECAR_DIR, { recursive: true })

  if (!FORCE && fs.existsSync(sidecarPath)) {
    log_success(`"${name}" already exists, skipping download`)
    return
  }

  const tempDir = path.join(TEMP_DIR, name)
  const tempZip = path.join(tempDir, zipFile)
  const tempExe = path.join(tempDir, exeFile)
  await fsp.mkdir(tempDir, { recursive: true })

  try {
    const expectedSha256 = requirePinnedSha256(zipFile)
    if (fs.existsSync(tempZip) && expectedSha256) {
      const existingBuf = await fsp.readFile(tempZip)
      const actualHex = createHash('sha256').update(existingBuf).digest('hex')
      if (actualHex !== expectedSha256.toLowerCase()) {
        await fsp.rm(tempZip, { force: true })
      }
    }
    if (!fs.existsSync(tempZip)) {
      await downloadFile(downloadURL, tempZip, expectedSha256)
    }

    if (zipFile.endsWith('.zip')) {
      const zip = new AdmZip(tempZip)
      zip.getEntries().forEach((entry) => {
        log_debug(`"${name}" entry: ${entry.entryName}`)
      })
      zip.extractAllTo(tempDir, true)
      // Try renaming according to exeFile, otherwise find the first executable file
      if (fs.existsSync(tempExe)) {
        await fsp.rename(tempExe, sidecarPath)
      } else {
        // Search candidates
        const files = await fsp.readdir(tempDir)
        const candidate = files.find(
          (f) =>
            f === path.basename(exeFile) ||
            f.endsWith('.exe') ||
            !f.includes('.'),
        )
        if (!candidate)
          throw new Error(`Expected binary not found in ${tempDir}`)
        await fsp.rename(path.join(tempDir, candidate), sidecarPath)
      }
      log_success(`unzip finished: "${name}"`)
    } else if (zipFile.endsWith('.tgz')) {
      await extract({ cwd: tempDir, file: tempZip })
      const files = await fsp.readdir(tempDir)
      log_debug(`"${name}" extracted files:`, files)
      // Prioritize searching for the given exeFile or known prefixes
      let extracted = files.find(
        (f) =>
          f === path.basename(exeFile) ||
          f.startsWith('\u865a\u7a7a\u7ec8\u7aef-') ||
          !f.includes('.'),
      )
      if (!extracted) extracted = files[0]
      if (!extracted) throw new Error(`Expected file not found in ${tempDir}`)
      await fsp.rename(path.join(tempDir, extracted), sidecarPath)
      execSync(`chmod 755 ${sidecarPath}`)
      log_success(`tgz processed: "${name}"`)
    } else {
      // .gz
      const readStream = fs.createReadStream(tempZip)
      const writeStream = fs.createWriteStream(sidecarPath)
      await new Promise((resolve, reject) => {
        readStream
          .pipe(zlib.createGunzip())
          .on('error', (e) => {
            log_error(`gunzip error for ${name}:`, e.message)
            reject(e)
          })
          .pipe(writeStream)
          .on('finish', () => {
            resolve()
          })
          .on('error', (e) => {
            log_error(`write stream error for ${name}:`, e.message)
            reject(e)
          })
      })
      log_success(`gz binary processed: "${name}"`)
    }
  } catch (err) {
    await fsp.rm(sidecarPath, { recursive: true, force: true })
    throw err
  } finally {
    await fsp.rm(tempDir, { recursive: true, force: true })
  }
}

async function resolveResource(binInfo) {
  const { file, downloadURL, localPath, dir, expectedSha256 = null } = binInfo
  const baseDir = dir ?? RESOURCES_DIR
  const targetPath = path.join(baseDir, file)

  if (!FORCE && fs.existsSync(targetPath) && !downloadURL && !localPath) {
    try {
      if (fs.statSync(targetPath).size > 0) {
        log_success(`"${file}" already exists, skipping`)
        return
      }
    } catch {}
  }

  if (downloadURL) {
    if (!FORCE && fs.existsSync(targetPath)) {
      try {
        if (fs.statSync(targetPath).size > 0) {
          log_success(`"${file}" already exists, skipping download`)
          return
        }
      } catch {}
    }
    await fsp.mkdir(baseDir, { recursive: true })
    await downloadFile(downloadURL, targetPath, expectedSha256)
    await updateHashCache(targetPath)
  }

  if (localPath) {
    if (!(await hasFileChanged(localPath, targetPath))) {
      return
    }
    await fsp.mkdir(baseDir, { recursive: true })
    await fsp.copyFile(localPath, targetPath)
    await updateHashCache(targetPath)
    log_success(`Copied file: ${file}`)
  }

  log_success(`${file} finished`)
}

// SimpleSC.dll (win plugin)
const resolvePlugin = async () => {
  const url =
    'https://nsis.sourceforge.io/mediawiki/images/e/ef/NSIS_Simple_Service_Plugin_Unicode_1.30.zip'
  const tempDir = path.join(TEMP_DIR, 'SimpleSC')
  const tempZip = path.join(
    tempDir,
    'NSIS_Simple_Service_Plugin_Unicode_1.30.zip',
  )
  const tempDll = path.join(tempDir, 'SimpleSC.dll')
  const pluginDir = path.join(process.env.APPDATA || '', 'Local/NSIS')
  const pluginPath = path.join(pluginDir, 'SimpleSC.dll')
  await fsp.mkdir(pluginDir, { recursive: true })
  await fsp.mkdir(tempDir, { recursive: true })
  if (!FORCE && fs.existsSync(pluginPath)) return
  try {
    const expectedSha256 = requirePinnedSha256(
      'NSIS_Simple_Service_Plugin_Unicode_1.30.zip',
    )
    if (fs.existsSync(tempZip) && expectedSha256) {
      const existingBuf = await fsp.readFile(tempZip)
      const actualHex = createHash('sha256').update(existingBuf).digest('hex')
      if (actualHex !== expectedSha256.toLowerCase()) {
        await fsp.rm(tempZip, { force: true })
      }
    }
    if (!fs.existsSync(tempZip)) {
      await downloadFile(url, tempZip, expectedSha256)
    }
    const zip = new AdmZip(tempZip)
    zip
      .getEntries()
      .forEach((entry) => log_debug(`"SimpleSC" entry`, entry.entryName))
    zip.extractAllTo(tempDir, true)
    if (fs.existsSync(tempDll)) {
      await fsp.cp(tempDll, pluginPath, { recursive: true, force: true })
      log_success(`unzip finished: "SimpleSC"`)
    } else {
      // If the dll name is different, try to find the dll
      const files = await fsp.readdir(tempDir)
      const dll = files.find((f) => f.toLowerCase().endsWith('.dll'))
      if (dll) {
        await fsp.cp(path.join(tempDir, dll), pluginPath, {
          recursive: true,
          force: true,
        })
        log_success(`unzip finished: "SimpleSC" (found ${dll})`)
      } else {
        throw new Error('SimpleSC.dll not found in zip')
      }
    }
  } finally {
    await fsp.rm(tempDir, { recursive: true, force: true })
  }
}

// =======================
// Other resource resolvers (service, mmdb, geosite, enableLoopback)
// =======================
// IMPORTANT: pinned to a known-good daemon release — do NOT fetch from
// /releases/latest. On 2026-07-23 upstream published v2.5.0, whose daemon fails
// to start the Windows service (cannot open "C:\ProgramData\clash-verge-service",
// os error 5 -> ExitCode 1), which broke TUN mode in v2.7.4 / v2.7.5. v2.3.3 is
// the last release before that regression (it shipped fine in v2.7.3).
const SERVICE_LATEST_URL =
  'https://github.com/clash-verge-rev/clash-verge-service-ipc/releases/tag/v2.3.3'
const SERVICE_URL_PREFIX =
  'https://github.com/clash-verge-rev/clash-verge-service-ipc/releases/download'
let SERVICE_VERSION

const SERVICE_BINARIES = [
  'clash-verge-service',
  'clash-verge-service-install',
  'clash-verge-service-uninstall',
]

function serviceFileInfo(name) {
  return {
    sourceFile: `${name}.exe`,
    targetFile: `${name}.exe`,
  }
}

function parseServiceVersionFromUrl(url) {
  const match = url.match(/\/releases\/tag\/([^/?#]+)/)
  return match ? decodeURIComponent(match[1]) : null
}

async function getLatestServiceVersion() {
  if (!ALLOW_UNPINNED_PREBUILD) {
    SERVICE_VERSION = PINNED_SERVICE_VERSION
    log_info(`Using pinned service version: ${SERVICE_VERSION}`)
    return
  }
  if (!FORCE) {
    const cached = await getCachedVersion('SERVICE_VERSION')
    if (cached) {
      SERVICE_VERSION = cached
      return
    }
  }

  const options = {}
  const httpProxy =
    process.env.HTTP_PROXY ||
    process.env.http_proxy ||
    process.env.HTTPS_PROXY ||
    process.env.https_proxy
  if (httpProxy) options.agent = new HttpsProxyAgent(httpProxy)

  try {
    const response = await fetch(SERVICE_LATEST_URL, {
      ...options,
      method: 'GET',
      redirect: 'follow',
    })
    if (!response.ok)
      throw new Error(
        `Failed to fetch ${SERVICE_LATEST_URL}: ${response.status}`,
      )

    SERVICE_VERSION = parseServiceVersionFromUrl(response.url)
    if (!SERVICE_VERSION)
      throw new Error(
        `Unable to resolve service release tag from ${response.url}`,
      )

    log_info(`Latest service version: ${SERVICE_VERSION}`)
    await setCachedVersion('SERVICE_VERSION', SERVICE_VERSION)
  } catch (err) {
    log_error('Error fetching latest service version:', err.message)
    process.exit(1)
  }
}

async function findExtractedFile(dir, fileName) {
  const entries = await fsp.readdir(dir, { withFileTypes: true })
  for (const entry of entries) {
    const entryPath = path.join(dir, entry.name)
    if (entry.isFile() && entry.name === fileName) return entryPath
    if (entry.isDirectory()) {
      const found = await findExtractedFile(entryPath, fileName)
      if (found) return found
    }
  }
  return null
}

async function resolveServiceBundle() {
  const files = SERVICE_BINARIES.map((name) => {
    const info = serviceFileInfo(name)
    return {
      ...info,
      targetPath: path.join(SERVICE_DIR, info.targetFile),
    }
  })

  if (!FORCE && files.every(({ targetPath }) => fs.existsSync(targetPath))) {
    log_success('"clash-verge-service-ipc" already exists, skipping download')
    return
  }

  await getLatestServiceVersion()

  const archiveExt = 'zip'
  const archiveFile = `clash-verge-service-ipc-${SERVICE_VERSION}-${SIDECAR_HOST}.${archiveExt}`
  const downloadURL = `${SERVICE_URL_PREFIX}/${SERVICE_VERSION}/${archiveFile}`
  const tempDir = path.join(TEMP_DIR, 'clash-verge-service-ipc')
  const tempArchive = path.join(tempDir, archiveFile)

  await fsp.mkdir(tempDir, { recursive: true })
  await fsp.mkdir(SERVICE_DIR, { recursive: true })

  try {
    await downloadFile(
      downloadURL,
      tempArchive,
      requirePinnedSha256(archiveFile),
    )

    const zip = new AdmZip(tempArchive)
    zip
      .getEntries()
      .forEach((entry) =>
        log_debug('"clash-verge-service-ipc" entry:', entry.entryName),
      )
    zip.extractAllTo(tempDir, true)

    for (const { sourceFile, targetFile, targetPath } of files) {
      const extractedFile = await findExtractedFile(tempDir, sourceFile)
      if (!extractedFile) {
        throw new Error(`Expected binary ${sourceFile} not found in archive`)
      }

      await fsp.copyFile(extractedFile, targetPath)
      await updateHashCache(targetPath)
      log_success(`Extracted service file: ${targetFile}`)
    }

    log_success(`service bundle finished: ${archiveFile}`)
  } finally {
    await fsp.rm(tempDir, { recursive: true, force: true })
  }
}

async function isValidGeoFile(filePath, minBytes, requiredMarker) {
  if (!fs.existsSync(filePath)) return false
  try {
    const stat = await fsp.stat(filePath)
    if (stat.size < minBytes) return false
    if (!requiredMarker) return true
    const buf = await fsp.readFile(filePath)
    return buf.includes(requiredMarker)
  } catch {
    return false
  }
}

async function resolveGeoDataFile({
  file,
  downloadURL,
  minBytes,
  requiredMarker = null,
}) {
  const targetPath = path.join(RESOURCES_DIR, file)
  const tempPath = path.join(TEMP_DIR, `${file}.tmp`)

  if (!FORCE && (await isValidGeoFile(targetPath, minBytes, requiredMarker))) {
    log_success(
      `"${file}" already exists and passed validation, skipping download`,
    )
    return
  }

  await fsp.mkdir(RESOURCES_DIR, { recursive: true })
  await fsp.mkdir(TEMP_DIR, { recursive: true })

  try {
    await downloadFile(downloadURL, tempPath)
    if (!(await isValidGeoFile(tempPath, minBytes, requiredMarker))) {
      throw new Error(
        `Downloaded "${file}" failed size/format validation (minBytes=${minBytes})`,
      )
    }
    await fsp.copyFile(tempPath, targetPath)
    await fsp.rm(tempPath, { force: true })
    await updateHashCache(targetPath)
    log_success(`${file} verified and updated`)
  } catch (err) {
    await fsp.rm(tempPath, { force: true }).catch(() => {})
    if (await isValidGeoFile(targetPath, minBytes, requiredMarker)) {
      log_info(
        `Failed to update "${file}" (${err.message}); reusing validated local cache`,
      )
      return
    }
    throw new Error(
      `Failed to fetch "${file}" from ${downloadURL}: ${err.message}. Ensure GitHub is reachable or set HTTP_PROXY/HTTPS_PROXY.`,
      { cause: err },
    )
  }
}

const MAXMIND_METADATA_MARKER = Buffer.concat([
  Buffer.from([0xab, 0xcd, 0xef]),
  Buffer.from('MaxMind.com', 'ascii'),
])

const resolveMmdb = () =>
  resolveGeoDataFile({
    file: 'Country.mmdb',
    downloadURL: `https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/country.mmdb`,
    minBytes: 1024 * 1024,
    requiredMarker: MAXMIND_METADATA_MARKER,
  })
const resolveGeosite = () =>
  resolveGeoDataFile({
    file: 'geosite.dat',
    downloadURL: `https://github.com/MetaCubeX/meta-rules-dat/releases/download/latest/geosite.dat`,
    minBytes: 1024 * 1024,
  })
const resolveEnableLoopback = () =>
  resolveResource({
    file: 'enableLoopback.exe',
    downloadURL: `https://github.com/Kuingsmile/uwp-tool/releases/download/latest/enableLoopback.exe`,
    expectedSha256: requirePinnedSha256('enableLoopback.exe'),
  })

// GFWList 规则集随包预置（BUG-309）：
// 每次构建/发版时主动拉取最新 Loyalsoldier/clash-rules gfw.txt（~95KB）写入
// src-tauri/resources/gfwlist.yaml，运行期由 init_resources 释放到
// <app_home_dir>/ruleset/gfwlist.yaml，使全新安装第 0 毫秒即具备完整境外域名分流，
// 无需首次启动时联网等待拉取；后续运行期仍由内核按 interval: 86400 定时自动更新。
const GFWLIST_URLS = [
  'https://github.com/Loyalsoldier/clash-rules/releases/latest/download/gfw.txt',
  'https://cdn.jsdelivr.net/gh/Loyalsoldier/clash-rules@release/gfw.txt',
  'https://fastly.jsdelivr.net/gh/Loyalsoldier/clash-rules@release/gfw.txt',
  'https://cdn.jsdmirror.com/gh/Loyalsoldier/clash-rules@release/gfw.txt',
]

const resolveGfwlist = async () => {
  const file = 'gfwlist.yaml'
  const targetPath = path.join(RESOURCES_DIR, file)
  const tempPath = path.join(TEMP_DIR, `${file}.tmp`)

  await fsp.mkdir(RESOURCES_DIR, { recursive: true })
  await fsp.mkdir(TEMP_DIR, { recursive: true })

  let lastErr = null
  for (const url of GFWLIST_URLS) {
    try {
      await downloadFile(url, tempPath)
      const content = await fsp.readFile(tempPath, 'utf8')
      if (!content.includes('payload:') || content.length < 1024) {
        throw new Error(`Invalid gfwlist payload downloaded from ${url}`)
      }
      await fsp.copyFile(tempPath, targetPath)
      await fsp.rm(tempPath, { force: true })
      await updateHashCache(targetPath)
      log_success(
        `"${file}" fetched latest from ${url} (${content.length} bytes)`,
      )
      return
    } catch (err) {
      lastErr = err
      log_info(`Failed to fetch ${file} from ${url}: ${err.message}`)
    }
  }

  // 离线开发兜底：若全部镜像均不可达但本地已有合法缓存，则保留现有文件不中断本地构建
  if (fs.existsSync(targetPath)) {
    try {
      const stat = fs.statSync(targetPath)
      if (stat.size > 1024) {
        log_info(
          `All GFWList mirrors unreachable, reusing existing "${file}" (${stat.size} bytes)`,
        )
        return
      }
    } catch {}
  }

  throw lastErr ?? new Error(`Failed to resolve ${file}`)
}

// =======================
// Tasks
// =======================
const tasks = [
  {
    name: 'mini-mihomo',
    func: () =>
      getLatestReleaseVersion().then(() => resolveSidecar(clashMeta())),
    retry: 5,
  },
  { name: 'plugin', func: resolvePlugin, retry: 5, winOnly: true },
  { name: 'service', func: resolveServiceBundle, retry: 5 },
  { name: 'mmdb', func: resolveMmdb, retry: 5 },
  { name: 'geosite', func: resolveGeosite, retry: 5 },
  { name: 'gfwlist', func: resolveGfwlist, retry: 3 },
  {
    name: 'enableLoopback',
    func: resolveEnableLoopback,
    retry: 5,
    winOnly: true,
  },
  {
    name: 'copy_readme',
    func: async () => {
      const rootDocs = ['用户必读.txt', '轻量模式防误杀指南.txt']
      for (const docName of rootDocs) {
        const src = path.join(cwd, docName)
        if (!fs.existsSync(src)) {
          log_info(`${docName} not found, skipping copy`)
          continue
        }

        // Copy to src-tauri/ (for NSIS)
        const dest = path.join(cwd, 'src-tauri', docName)
        await fsp.copyFile(src, dest)
        log_success(`Copied ${docName} to src-tauri/`)

        // Copy to src-tauri/resources/ (bundled resource)
        const destRes = path.join(cwd, 'src-tauri', 'resources', docName)
        await fsp.copyFile(src, destRes)
        log_success(`Copied ${docName} to src-tauri/resources/`)
      }
    },
    retry: 3,
  },
]

async function runTask() {
  const task = tasks.shift()
  if (!task) return
  if (task.winOnly && platform !== 'win32') return runTask()

  for (let i = 0; i < task.retry; i++) {
    try {
      await task.func()
      break
    } catch (err) {
      log_error(`task::${task.name} try ${i} ==`, err.message)
      if (i === task.retry - 1) throw err
    }
  }
  return runTask()
}

runTask()
