# VideoDesk: vídeo animado na área de trabalho (Windows 10 e 11, 64 bits)

**Criado por Ezequiel Schuster**: https://informatica-ezequiel.web.app

Apoie com PIX (chave): `daaa8782-8873-4947-8933-a44ccd2612cc`
ou com PayPal: https://www.paypal.com/qrcodes/p2pqrc/PBJX3EJMY9RBL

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
| Meus vídeos | Até 100 vídeos (role com o mouse ou pelas setas); o × tira da lista (não apaga o arquivo) |
| Troca automática | Escolha o intervalo; alterna os vídeos da pasta escolhida ou, sem pasta, os de Meus vídeos. A pausa feita por você para o relógio |
| Pausar com janela maximizada / na bateria | Economiza CPU e GPU; a de janela maximizada vem desligada |
| Iniciar com o Windows | Abre no login, só com o ícone. Já vem ligado na primeira execução |
| Avisar sobre versão nova | Consulta o GitHub ao abrir e uma vez por dia (nenhum dado seu é enviado no pedido além do normal de um acesso web) |
| Vídeos de amostra | 6 vídeos vêm dentro do programa (pasta `res`); o `padrao.mp4` toca na primeira execução |
| Aba Ajustes | Idioma (PT, EN, ES, FR, DE), tema preto (padrão)/escuro/claro, cor de destaque e novidades |
| Aba Apps | Outros projetos do criador (LiguePC e Jarvis) |
| Aba Apoiar | QR Code e chave PIX, QR Code e link do PayPal |
| Rodapé | Link discreto para o LiguePC (abre a aba Apps) |
| Cartão de novidades | Aparece uma única vez depois de atualizar; tem "Não mostrar novamente" |

O topo do painel mostra se o vídeo está tocando ou o motivo da pausa.

## Contato, bugs e sugestões

**te1cnico@gmail.com** (também na aba **Contato** do programa).

## Publicar uma versão nova (para o criador)

1. Mude a versão (por exemplo, `1.7.0`) nestes quatro lugares:
   - `Cargo.toml`: `version = "1.7.0"`
   - `Cargo.lock`: a linha `version` logo abaixo de `name = "videodesk"`
   - `installer/videodesk.nsi`: `!define VERSION "1.7.0"`
   - `CHANGELOG.md`: um bloco novo `## [1.7.0] - AAAA-MM-DD` com o **SUMMARY** (texto do commit) e a lista do que mudou
2. No GitHub Desktop: escreva o **SUMMARY** do `CHANGELOG.md` e clique em **Commit** e **Push origin**.
3. Em **History**, crie a tag `v1.7.0` no commit do topo e clique em **Push origin**.

O GitHub compila e publica o instalador. Quem já usa o programa recebe o aviso.
Se esquecer algum dos quatro lugares, o `cargo test` falha e o GitHub não publica.

Ao atualizar, quem tinha o programa vê uma vez o cartão de novidades (ele reaparece a cada versão nova,
a menos que a pessoa clique em **Não mostrar novamente**). Para mudar o texto, edite `NewsText` em `src/i18n.rs`.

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
Uma tag `v1.6.2` enviada ao GitHub publica o instalador em **Releases**.

## Estrutura

- `src/app.rs`: bandeja, regras de pausa, troca automática e laço principal
- `src/hud.rs` e `src/panel.rs`: desenho e janela do painel (abas Painel, Ajustes, Apps, Apoiar e Contato)
- `src/i18n.rs`: todos os textos nos 5 idiomas (para traduzir ou corrigir, edite aqui)
- `src/theme.rs`: temas e cor de destaque
- `src/desktop.rs`: encaixe atrás dos ícones
- `src/player.rs` e `src/gif.rs`: vídeo e GIF
- `src/system.rs`: configuração, inicialização, arquivos, idioma do Windows, seletor de cor
- `src/author.rs`: dados do criador, QR do PIX e do PayPal, links dos outros apps
- `CHANGELOG.md`: registro de cada versão
- `src/update.rs`: aviso de versão nova
- `src/logic.rs`: regras com testes
- `installer/videodesk.nsi`: instalador
