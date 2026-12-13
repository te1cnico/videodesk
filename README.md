# VideoDesk: vídeo animado como papel de parede no Windows 10 e 11

Coloque um **vídeo MP4 ou um GIF** atrás dos ícones da área de trabalho. Leve, gratuito e em português.

## [⬇ Baixar o VideoDesk para Windows](../../releases/latest/download/VideoDesk-Setup.exe)

![Ilustração do painel do VideoDesk](docs/painel.png)

*Ilustração do painel; as fontes podem variar um pouco no seu Windows.*

## O que ele faz

- Vídeo ou GIF como papel de parede, atrás dos ícones
- Várias telas: o mesmo vídeo aparece em cada monitor
- Preencher, mostrar inteiro ou esticar
- Som opcional com controle de volume (vem desligado)
- Lista dos seus últimos vídeos
- Troca automática entre os vídeos de uma pasta (5, 15, 30 ou 60 minutos)
- Pausa sozinho com janela maximizada ou jogo, tela bloqueada, monitor desligado ou na bateria
- Inicia junto com o Windows, se você quiser
- Avisa quando há versão nova

## Como instalar

1. Baixe o `VideoDesk-Setup.exe` pelo link acima e abra.
2. Se aparecer **"O Windows protegeu o computador"**, clique em **Mais informações** e em **Executar assim mesmo**.
   O aviso aparece porque o programa ainda não tem assinatura digital.
3. Avance até o fim e deixe marcado **Abrir o VideoDesk**.

Não precisa de senha de administrador.

## Como usar

1. Clique em **Escolher vídeo** ou arraste um MP4 ou GIF para dentro do painel.
2. Minimize as janelas (`Win + D`) para ver o resultado.
3. Marque **Iniciar com o Windows** para o vídeo voltar depois de reiniciar.

Um clique no ícone perto do relógio abre o painel. O botão direito abre o menu rápido.
No Windows 11 o ícone pode estar dentro da setinha `^`.

## Perguntas comuns

**O vídeo parou. Por quê?**
O topo do painel mostra o motivo, como "janela maximizada" ou "na bateria". Cada pausa automática pode ser desligada em **Opções**.

**Quais formatos funcionam?**
O recomendado é MP4 com codec H.264, ou GIF. MOV, WMV, AVI, MKV e WEBM dependem dos codecs instalados no Windows.
Vídeos H.265/HEVC precisam da extensão HEVC da Microsoft Store.

**Meu Windows é a edição N.**
Instale o **Media Feature Pack** em Recursos opcionais.

**O antivírus bloqueou.**
Programas novos e sem assinatura digital podem ser marcados por engano. Não desligue o antivírus:
avise pelo e-mail abaixo qual antivírus bloqueou e com que mensagem.

**Como desinstalar?**
Configurações do Windows > Aplicativos > Aplicativos instalados > VideoDesk > Desinstalar.

## Privacidade

O programa não coleta dados. O único acesso à internet que ele faz sozinho é consultar este GitHub
para saber se há versão nova, e isso pode ser desligado no painel.

## Como funciona por dentro

Escrito em **Rust**, usando apenas recursos do próprio Windows:

| Parte | Tecnologia |
|---|---|
| Janela atrás dos ícones | Camada da área de trabalho do Explorer (`Progman` / `WorkerW`) |
| Vídeo | Media Foundation com Direct3D 11 (decodificação pela placa de vídeo) |
| GIF | Windows Imaging Component e Direct2D |
| Início com o Windows | Agendador de Tarefas |
| Instalador | NSIS |

O instalador é compilado pelo GitHub Actions a partir deste código.

## Contato, bugs e sugestões

- E-mail: **te1cnico@gmail.com**
- Ou abra um [chamado aqui no GitHub](../../issues/new)
- Site: https://informatica-ezequiel.web.app

## Apoie o criador

Gostou? O VideoDesk é gratuito. Apoie com um PIX de qualquer valor.

<img src="docs/pix.png" alt="QR Code PIX de Ezequiel Schuster" width="220">

Chave PIX: `daaa8782-8873-4947-8933-a44ccd2612cc`

---

© 2026 Ezequiel Schuster
