# VideoDesk: vídeo animado na área de trabalho (Windows 10 e 11, 64 bits)

**Criado por Ezequiel Schuster**: https://informatica-ezequiel.web.app

Apoie com um PIX (chave): `daaa8782-8873-4947-8933-a44ccd2612cc`

## Instalar

1. Dê dois cliques em `VideoDesk-Setup.exe`.
2. Se aparecer "O Windows protegeu o computador": clique em **Mais informações** e em **Executar assim mesmo**.
   O aviso aparece porque o programa não tem assinatura digital.
3. Avance até o fim e deixe marcado **Abrir o VideoDesk**.

Não precisa de administrador. São criados atalhos no Menu Iniciar e na área de trabalho.

## Usar

- Dois cliques no atalho (ou um clique no ícone perto do relógio) abrem o painel.
- Botão direito no ícone abre o menu rápido.
- Arraste um MP4 ou GIF para dentro do painel.

| No painel | O que faz |
|---|---|
| Escolher vídeo / Pausar / Remover | Controles principais |
| Som e barra de volume | O vídeo começa sem som |
| Preencher / Mostrar inteiro / Esticar | Como o vídeo ocupa a tela |
| Meus vídeos | Os 6 últimos usados; o × tira da lista (não apaga o arquivo) |
| Troca automática | Escolha uma pasta e o intervalo; só conta o tempo em que o vídeo está tocando |
| Pausar com janela maximizada / na bateria | Economiza CPU e GPU |
| Iniciar com o Windows | Abre no login, só com o ícone |
| Avisar sobre versão nova | Consulta o GitHub ao abrir e uma vez por dia (nenhum dado seu é enviado no pedido além do normal de um acesso web) |
| Aba Apoiar | QR Code e chave PIX |

O topo do painel mostra se o vídeo está tocando ou o motivo da pausa.

## Contato, bugs e sugestões

**te1cnico@gmail.com** (também na aba **Contato** do programa).

## Publicar uma versão nova (para o criador)

1. Mude `version = "..."` no `Cargo.toml` (por exemplo, `1.6.0`).
2. No GitHub Desktop: **Commit** e **Push origin**.
3. Em **History**, crie a tag `v1.6.0` no commit do topo e clique em **Push origin**.

O GitHub compila e publica o instalador. Quem já usa o programa recebe o aviso.

## Formatos

Para vídeos, use MP4 com codec H.264, de preferência na resolução da tela. MOV, WMV, AVI, MKV e WEBM
dependem dos codecs instalados no Windows. H.265/HEVC precisa da extensão HEVC da Microsoft Store.
GIF animado também funciona. Para vídeos longos, o MP4 é bem mais leve que o GIF.
Windows edição "N": instale o **Media Feature Pack** em Recursos opcionais.

## Desinstalar

Configurações do Windows > Aplicativos > Aplicativos instalados > **VideoDesk** > Desinstalar.

## Compilar o código (opcional)

1. Instale o Rust pelo site https://rustup.rs.
2. Quando o instalador pedir, instale o **Visual Studio Build Tools** com
   "Desenvolvimento para desktop com C++" (inclui o Windows SDK).
3. Extraia o `VideoDesk-codigo.zip`, abra o terminal dentro da pasta `videodesk` e rode:

       cargo test
       cargo build --release

4. O programa sai em `target\release\videodesk.exe`.
5. Para gerar o instalador, instale o NSIS e rode `makensis videodesk.nsi` dentro da pasta `installer`.

## Compilar no GitHub (sem instalar nada no PC)

O arquivo `.github/workflows/compilar.yml` compila no Windows do próprio GitHub.
Aba **Actions** > **Compilar VideoDesk** > o instalador fica em **Artifacts**.
Uma tag `v1.4.0` enviada ao GitHub publica o instalador em **Releases**.

## Estrutura

- `src/app.rs`: bandeja, regras de pausa, troca automática e laço principal
- `src/hud.rs` e `src/panel.rs`: desenho e janela do painel
- `src/desktop.rs`: encaixe atrás dos ícones
- `src/player.rs` e `src/gif.rs`: vídeo e GIF
- `src/system.rs`: configuração, inicialização, arquivos
- `src/update.rs`: aviso de versão nova
- `src/logic.rs`: regras com testes
- `installer/videodesk.nsi`: instalador
