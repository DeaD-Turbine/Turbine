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

# O conteúdo do zip, com os nomes no padrão do zip (barra normal; o Compress-Archive do PowerShell 5.1 grava "\"):
# o launcher na raiz, o motor em engine/ e um LEIA-ME. Os launchers instalados pegam só os dois exes, por esses nomes:
# não mude a raiz do zip, ou a atualização automática das versões antigas deixa de achar os arquivos.
Add-Type -AssemblyName System.IO.Compression
Add-Type -AssemblyName System.IO.Compression.FileSystem
$leiame = @"
AconteseNvidia v$Versao
https://github.com/Rafa23xz/AconteseNvidia

1. Extraia TUDO deste zip numa pasta sua, que pode ser a do jogo (botão direito no zip >
   Extrair Tudo). Ficam:
     AconteseNvidia.exe       o launcher
     engine\victory.exe       o motor (fica nesta pasta engine, ao lado do launcher)
2. Abra o AconteseNvidia.exe e vá em INSTALAÇÃO: escolha a pasta do seu jogo (se o launcher
   estiver dentro dela, ele acha sozinho), baixe os arquivos da NVIDIA e prepare os shaders.
3. INÍCIO > JOGAR. Com o jogo aberto, o launcher fecha sozinho.

Tudo fica nesta pasta: a configuração (AconteseNvidia.toml) e, em acontese\, os saves e logs,
o cache de shaders, os arquivos da NVIDIA e as configurações do F1. A pasta é portátil: pode
mover ou copiar. Na INSTALAÇÃO dá para escolher outra pasta para cada coisa.

Se o launcher disser que falta o motor, clique em BAIXAR O MOTOR (ou ESCOLHER, para a pasta onde
ele está): ele baixa das Releases do GitHub e confere a assinatura. As próximas versões chegam
pelo botão ATUALIZAR, com o launcher e o motor, sem perder os shaders preparados.

Código aberto: o motor e o launcher são GPL. O código desta versão (o mesmo destes exes) fica em
https://github.com/Rafa23xz/AconteseNvidia/tree/v$Versao e no "Source code" da Release. O
launcher o abre em ATUALIZAÇÕES > CÓDIGO ABERTO. Para testar um motor seu, em INSTALAÇÃO > MOTOR
> ESCOLHER PASTA, aponte para a pasta do seu victory.exe.

Requisitos: Windows 11, GPU NVIDIA RTX e a sua cópia do jogo (Xbox Series, versão 1.0.2.1).
Nada do jogo vem neste pacote.
"@ -replace "`r?`n", "`r`n"
$arquivo = [System.IO.Compression.ZipFile]::Open($zip, [System.IO.Compression.ZipArchiveMode]::Create)
try {
    $nivel = [System.IO.Compression.CompressionLevel]::Optimal
    [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($arquivo, $Launcher, 'AconteseNvidia.exe', $nivel)
    [void][System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile($arquivo, $Motor, 'engine/victory.exe', $nivel)
    $escritor = New-Object System.IO.StreamWriter(($arquivo.CreateEntry('LEIA-ME.txt', $nivel).Open()), (New-Object System.Text.UTF8Encoding($true)))
    $escritor.Write($leiame)
    $escritor.Dispose()
} finally {
    $arquivo.Dispose()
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
