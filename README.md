# GC Launcher — Slint

Launcher visual de Assetto Corsa com Rust + Slint, direcionado ao GameHub/Wine no POCO F7.

## Escopo visual

A meta desta etapa é reconstruir a interface **Drive > Quick** do Content Manager em 1600 × 739, incluindo Practice, Hotlap, Race, More, menus, popups e diálogos. Os dados da interface são mocks fixos; controles respondem visualmente, sem iniciar sessões ou alterar configurações reais do Assetto Corsa.

A tela foi reorganizada em um único componente de estado visual: `ui/screens/drive-quick.slint`. Os controles reutilizáveis ficam em `ui/components.slint`, e a paleta/medidas centralizadas em `ui/theme.slint`.

## Arquitetura

- Rust + Slint 1.19.1. Não usa egui nem Tauri.
- Janela fixa em 1600 × 739.
- Renderizador padrão: Slint Software + Winit.
- Renderizador alternativo: FemtoVG, selecionável na inicialização.
- Fontes e imagens referenciadas pela UI são embutidas pelo `EmbedFiles`.
- Build Windows x64 MSVC com `crt-static`.
- Sem .NET, WebView2, instalador ou processo auxiliar.

## Imagens

Os arquivos de `assets/ui` são recursos locais embutidos:
- `background.jpg`: fundo sintético temporário; ainda não reproduz com precisão o fundo fotográfico do Content Manager.
- `car-preview.jpg`: recorte do carro visível nas capturas de referência fornecidas nesta conversa.
- `track-preview.jpg`: recorte do mapa de Nordschleife visível nas capturas de referência fornecidas nesta conversa.

Os dois previews foram derivados das imagens fornecidas pelo usuário, não extraídos dos arquivos internos do Content Manager. O fundo continua provisório.

## Ambiente-alvo de teste

- POCO F7
- HyperOS 4.0.3.0.XOLMIXM
- GameHub 6.3.2
- FEX Fex_20261109
- Wine wine10.6-arm64x-2
- DXVK dxvk-2.3.1-arm64ec-async
- Turnip v26.3.0-b12
- Translation preset Extremo

Essas são anotações de teste, não dependências de runtime.

## Compilar localmente

Instale Rust stable e as ferramentas C++ do Visual Studio Build Tools:

```powershell
$env:RUSTFLAGS = "-C target-feature=+crt-static"
cargo build --release --target x86_64-pc-windows-msvc
```

O executável será criado em:

`target\x86_64-pc-windows-msvc\release\gc-launcher.exe`

## Renderizadores e estados

```powershell
.\gc-launcher.exe --renderer=software --mode=practice
.\gc-launcher.exe --renderer=femtovg --mode=race
.\gc-launcher.exe --renderer=software --mode=hotlap
```

## CI

GitHub Actions executa formatação, verificação de compilação no Linux e build Windows x64. O artefato `gc-launcher-windows-x64` contém o .exe.

## Privacidade

O app visual não implementa telemetria, analytics, sincronização na nuvem, envio de crash reports ou requisições de rede em runtime. Os workflows usam permissões mínimas e não precisam de secrets. O repositório público e o GitHub Actions ainda retêm metadados normais de commit e execução.

Consulte [PRIVACY.md](PRIVACY.md) e [SECURITY.md](SECURITY.md).
