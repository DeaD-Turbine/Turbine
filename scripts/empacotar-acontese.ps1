# Monta o pacote de uma Release do AconteseNvidia: AconteseNvidia.exe + engine\victory.exe num zip, e a assinatura
# (.zip.sig) feita com a chave privada de quem publica. A chave privada nunca vai para o repositório.
#
# Uso (depois de `cargo build --release -p victory -p acontese`):
#   powershell -ExecutionPolicy Bypass -File scripts\empacotar-acontese.ps1 -Chave <acontese-chave-privada.bin>
# Saem dist\AconteseNvidia-v<versão>.zip e .zip.sig: suba os dois numa Release com a tag v<versão>.
# A primeira vez, crie as chaves com `AconteseNvidia.exe --gerar-chave <pasta fora do repositório>` e ponha o conteúdo
# de acontese-chave-publica.txt em CHAVE_PUBLICA (apps/acontese/src/atualizar.rs) antes de compilar.
param(
    [Parameter(Mandatory = $true)] [string]$Chave,
    [string]$Launcher = 'target\release\AconteseNvidia.exe',
    [string]$Motor = 'target\release\victory.exe',
    [string]$Saida = 'dist',
    [string]$Versao = ''
)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path -Parent $PSScriptRoot

if (-not $Versao) {
    $linha = Select-String -Path (Join-Path $raiz 'apps\acontese\Cargo.toml') -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
    if (-not $linha) { throw 'não achei a versão em apps\acontese\Cargo.toml' }
    $Versao = $linha.Matches[0].Groups[1].Value
}
foreach ($arquivo in @($Launcher, $Motor, $Chave)) {
    if (-not (Test-Path -LiteralPath $arquivo)) { throw "não achei $arquivo" }
}
$Launcher = (Resolve-Path -LiteralPath $Launcher).Path
$Motor = (Resolve-Path -LiteralPath $Motor).Path
$Chave = (Resolve-Path -LiteralPath $Chave).Path

New-Item -ItemType Directory -Force $Saida | Out-Null
$Saida = (Resolve-Path -LiteralPath $Saida).Path
$zip = Join-Path $Saida "AconteseNvidia-v$Versao.zip"
$sig = "$zip.sig"
foreach ($velho in @($zip, $sig, "$sig.erro.txt")) { if (Test-Path -LiteralPath $velho) { Remove-Item -LiteralPath $velho } }

# O conteúdo do zip: o launcher na raiz e o motor em engine\.
$temp = Join-Path ([IO.Path]::GetTempPath()) ("acontese-pacote-" + [Guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Force (Join-Path $temp 'engine') | Out-Null
try {
    Copy-Item -LiteralPath $Launcher -Destination (Join-Path $temp 'AconteseNvidia.exe')
    Copy-Item -LiteralPath $Motor -Destination (Join-Path $temp 'engine\victory.exe')
    Compress-Archive -Path (Join-Path $temp '*') -DestinationPath $zip -CompressionLevel Optimal
} finally {
    Remove-Item -LiteralPath $temp -Recurse -Force
}

# A assinatura, pelo próprio launcher (CNG do Windows, ECDSA P-256 sobre o SHA-256 do zip).
$p = Start-Process -FilePath $Launcher -ArgumentList @('--assinar', "`"$zip`"", "`"$Chave`"") -Wait -PassThru
if ($p.ExitCode -ne 0 -or -not (Test-Path -LiteralPath $sig)) {
    $erro = if (Test-Path -LiteralPath "$sig.erro.txt") { Get-Content -Raw -LiteralPath "$sig.erro.txt" } else { "código $($p.ExitCode)" }
    throw "a assinatura falhou: $erro"
}

# Confere como a atualização vai conferir: a assinatura contra a chave pública embutida no launcher do pacote.
$p = Start-Process -FilePath $Launcher -ArgumentList @('--conferir', "`"$zip`"") -Wait -PassThru
if ($p.ExitCode -ne 0) {
    $erro = if (Test-Path -LiteralPath "$sig.erro.txt") { Get-Content -Raw -LiteralPath "$sig.erro.txt" } else { "código $($p.ExitCode)" }
    Remove-Item -LiteralPath $sig
    throw "a assinatura não confere com a chave pública do launcher (a chave privada é de outro par?): $erro"
}

$hash = (Get-FileHash -Algorithm SHA256 -LiteralPath $zip).Hash
''
"Pacote da versão $Versao pronto:"
"  $zip ($([math]::Round((Get-Item -LiteralPath $zip).Length / 1MB, 1)) MB, SHA-256 $hash)"
"  $sig (conferida com a chave pública do launcher)"
"Suba os dois numa Release com a tag v$Versao (a mais nova, não marcada como pré-lançamento)."
