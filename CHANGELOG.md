# Histórico de versões

Cada atualização é registrada aqui. Para publicar uma versão nova, siga os passos da seção
**Publicar uma versão nova** no `LEIA-ME.md`. O teste automático confere que a versão do
`Cargo.toml`, do `Cargo.lock`, do `installer/videodesk.nsi` e deste arquivo é a mesma.

## [1.6.2] - 2026-12-29

**SUMMARY para o GitHub Desktop:** `v1.6.2: troca automática corrigida, 5 vídeos de amostra e dica 16:9`

### Corrigido
- **Troca automática parada no primeiro vídeo:** o tempo só contava com o vídeo tocando e congelava com uma janela maximizada. Agora o relógio conta o tempo real; se o vídeo estiver escondido na hora, a troca acontece quando ele voltar a aparecer. A pausa feita por você continua parando o relógio.
- **Escolher pasta:** todos os vídeos da pasta agora aparecem na lista **Meus vídeos**, de uma vez.
- **Troca automática sem pasta:** alterna os vídeos da lista **Meus vídeos**.

### Novo
- **5 vídeos de amostra** já na lista **Meus vídeos** (também para quem atualiza). A lista guarda até 100 itens e rola com a roda do mouse ou pelas setas.
- **Ajuste na tela** (no Painel e na aba Ajustes): dica do formato ideal (16:9) e link para https://motionbgs.com.

### Mudou
- **Pausar com janela maximizada** agora vem desligado, inclusive para quem atualiza. Dá para ligar em **Opções**.

## [1.6.1] - 2026-12-27

**SUMMARY para o GitHub Desktop:** `v1.6.1: aviso de atualização sem reiniciar e imagem real no README`

### Corrigido
- **Atualização só aparecia depois de fechar e abrir o app:** o programa procurava versão nova apenas ao iniciar e uma vez por dia. Agora confere também **ao abrir o painel** (no máximo a cada 10 minutos) e **a cada 6 horas**.
- **README:** a imagem do painel agora é uma captura real da versão 1.6 (com o vídeo padrão).

## [1.6.0] - 2026-12-17

**SUMMARY para o GitHub Desktop:** `v1.6.0: idiomas, cores e temas, apoio via PayPal e apps do criador`

### Novo
- **Idiomas:** português, inglês, espanhol, francês e alemão. Usa o idioma do Windows na primeira vez e dá para trocar na aba **Ajustes**. O instalador também fala esses idiomas.
- **Cores e temas:** tema escuro, preto ou claro e cor de destaque (8 prontas ou qualquer cor pelo seletor do Windows). Tudo é salvo.
- **Doação pelo PayPal:** a aba **Apoiar** agora tem o QR Code e o link do PayPal ao lado do PIX. O QR também está no `README.md`.
- **Aba Apps:** apresenta os outros projetos do criador (LiguePC e Jarvis). Nada fica fixo na tela.
- **Cartão de novidades:** aparece uma única vez depois de atualizar o VideoDesk, com a opção **Não mostrar novamente** (e um interruptor em **Ajustes**).
- **Rodapé:** um link discreto para o LiguePC.
- **Vídeo padrão:** o programa já vem com um vídeo (olhos animados, 5 s em laço) que toca na primeira execução. Ele fica dentro do `.exe` (`res/padrao.mp4`, 1,5 MB) e é copiado para `%APPDATA%\VideoDesk\padrao.mp4`. Dá para trocar ou remover pelo painel.

### Mudou
- **Tema preto** é o padrão (as cores escura e clara continuam em **Ajustes**).
- O PowerOn Remote agora se chama **LiguePC** (site em português, inglês e espanhol, mesmo endereço). O nome foi trocado na aba Apps, no cartão de novidades, no rodapé e na documentação.
- Descrições dos apps: Jarvis (assistente de voz offline em Rust, em português) e LiguePC (pelo celular ou navegador, na hora ou em horário marcado, sem abrir porta no roteador).
- **Iniciar com o Windows** agora vem marcado na primeira execução. Quem já usava o programa mantém a escolha que tinha.
- O status no topo ficou curto (REPRODUZINDO / PAUSADO); o motivo da pausa aparece sobre a miniatura do vídeo.

### Interno
- Novos arquivos `src/i18n.rs` (textos) e `src/theme.rs` (cores).
- Teste que impede esquecer a versão em algum arquivo.

## [1.5.0]

Versão anterior (base desta atualização): vídeo e GIF como papel de parede, troca automática de pasta,
pausas automáticas, aba Apoiar (PIX) e aba Contato.
