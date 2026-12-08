---
name: meta-ads-playbook
description: Planeja, cria, audita e acompanha anúncios da Meta (Facebook, Instagram, WhatsApp, Threads) para qualquer produto, pelo MCP meta-ads, com as regras do algoritmo atual (Andromeda, GEM, Advantage+, API de Conversões). Também prepara a medição de um produto novo antes do primeiro anúncio (Pixel com consentimento, API de Conversões, mapa de eventos). Lê um perfil do projeto (meta-ads.md) com conta, dataset, eventos e regras de conteúdo. Use quando a pessoa pedir para subir, planejar, revisar ou otimizar anúncios da Meta, perguntar por que uma campanha não entrega ou está cara, pedir conceitos de criativo, ou quiser preparar ou conferir o Pixel e a API de Conversões.
---

# meta-ads-playbook

Gerencia anúncios da Meta, para qualquer produto, pelo MCP `meta-ads`, seguindo um método de 11 regras sobre como a entrega da Meta funciona hoje. A skill é genérica. O que é de cada negócio (conta, dataset, eventos, oferta e o que os anúncios podem prometer) fica num **perfil do projeto**.

## 0. Antes de tudo

1. **Ache o perfil.** Procure `meta-ads.md` no projeto (raiz, `docs/`, `marketing/`, pastas de vendas ou redes sociais). Sem perfil, crie um a partir de [references/perfil-modelo.md](references/perfil-modelo.md), com a pessoa, antes de planejar ou mexer em campanha. Leia o perfil inteiro: as regras de conteúdo dele valem mais que qualquer sugestão desta skill.
2. **Carregue as tools do `meta-ads` de uma vez** (ToolSearch com `select:` e a lista separada por vírgula). Em toda chamada, mande o mesmo `client_conversation_id` e o `client_model`.
3. **Leia antes de mudar.** Conta (`ads_get_ad_accounts`: status, forma de pagamento), entidades (`ads_get_ad_entities`), dataset (`ads_get_dataset_details`, `ads_get_dataset_stats`, `ads_get_dataset_quality`). Siga as `next_actions` só de leitura que o `ads_get_ad_entities` devolver.

## Guarda-corpos (não negociáveis)

- **Dinheiro e publicação pedem o ok explícito da pessoa, a cada ação.** Criar campanha, conjunto ou anúncio, ativar, mudar orçamento, lance, público ou posicionamento, duplicar, impulsionar post. Mostre antes: o que muda, valor diário e total, e o que é afetado. Aprovação de uma ação não vale para a próxima.
- **Tudo nasce pausado** (`status: PAUSED`). A pessoa revisa no Gerenciador e só então você ativa, com outro ok.
- **Nada destrutivo sem confirmação:** apagar criativo, público, catálogo ou feed.
- **Sem dado pessoal em público personalizado** sem a pessoa pedir e confirmar a base legal (LGPD).
- **Política de anúncios:** nada de afirmar algo sobre a saúde, o corpo, a renda ou outra característica pessoal de quem vê o anúncio ("Você tem diabetes?"). Siga as regras do perfil sobre o que o produto pode prometer.
- **Os números deste método vêm de material de mercado e da própria Meta.** Use-os como direção, não como meta. Decida pelo que a conta mede.

## 1. O método: 11 regras

Cada regra tem o porquê, como conferir pelo MCP e o que fazer.

### R1. Segmente pelo criativo, não pelo público
O sistema de recuperação (Andromeda) escolhe quem vê cada anúncio pelo que está **dentro** dele. Dez variações quase iguais contam como uma ideia só e recebem o diagnóstico "Creative limited".
- **Conferir:** `creative_diversity_label` e `creative_diversity_data` no conjunto (`ads_get_ad_entities`, nível `adset`).
- **Fazer:** de 5 a 10 **conceitos** por conjunto, diferentes em ângulo, pessoa na câmera e formato. Monte a matriz da seção 3.

### R2. Mande as conversões pelo servidor
O Pixel sozinho perde boa parte das compras: bloqueio de rastreio no iPhone, bloqueadores de anúncio, cookies recusados.
- **Conferir:** `ads_get_dataset_details`. `server_last_fired_time` em 1970 quer dizer que a API de Conversões nunca enviou nada. Em `ads_get_dataset_stats` com `event_source: SERVER_ONLY`, veja quais eventos chegam pelo servidor. Em `ads_get_dataset_quality`, veja o EMQ (Event Match Quality) e a cobertura de cada chave.
- **Fazer:** Pixel e API de Conversões juntos, com o mesmo `event_id` para a Meta descartar a cópia. Mande e-mail e telefone normalizados e em SHA-256, `external_id`, `fbp`, `fbc`, IP e user agent. Ative a correspondência automática avançada do Pixel (`ads_dataset_update_automatic_matching`, com ok) quando o perfil permitir.

### R3. Otimize para o evento que dá dinheiro
A Meta traz mais do evento que você escolhe: campanha de visualização de página traz quem só visualiza.
- **Conferir:** `optimization_goal` e `promoted_object` do conjunto.
- **Fazer:** otimize para venda, assinatura ou lead qualificado, nunca para tráfego quando há evento de conversão. Mande todos os passos do funil, inclusive "lead virou cliente" (o limite antigo de 8 eventos acabou). Se a categoria do negócio tiver eventos padrão bloqueados (saúde e bem-estar perderam Purchase e Lead em 2025), otimize para um evento personalizado, como "consulta agendada".

### R4. Sem pilha de interesses
A Meta tirou a exclusão por segmentação detalhada e desligou a maior parte dos interesses. Conjuntos presos a interesses aposentados param de entregar.
- **Conferir:** `targeting` do conjunto.
- **Fazer:** público aberto (país, idade, idioma), com Advantage+ audience. O direcionamento vem do criativo (R1) e do evento (R3). Em lead-gen, compare a qualidade do lead antes de abrir o público de vez.

### R5. Deixe o Advantage+ rodar e dirija pelos eventos e criativos
O Advantage+ é o padrão em campanhas de venda, app e lead. As campanhas antigas de Advantage+ shopping e app não podem mais ser criadas pela API.
- **Fazer:** use a configuração nova (objetivo de vendas ou leads com Advantage+ ligado). Não tente recriar estruturas antigas.

### R6. Um comprador específico por anúncio
O modelo GEM lê o histórico de cada pessoa em ordem, e o recomendador generativo pesa o conteúdo do anúncio e o gosto de quem vê.
- **Fazer:** cada conceito nomeia uma situação concreta ("para enfermeiras de plantão noturno", "para quem atende sozinho no consultório"). Anúncio genérico casa com qualquer um, ou seja, com ninguém.

### R7. Diga do que se trata nos primeiros segundos
Um LLM lê cada Reel e post público para tirar o assunto e o tom.
- **Fazer:** fala clara, texto na tela e o produto em quadro logo no começo. Criativo vago ou "artístico" dá menos sinal e chega às pessoas erradas.

### R8. Anúncio em parceria com criador
É o formato que mais cresce. O anúncio sai do perfil do criador e chega a quem já confia nele.
- **Fazer:** inclua pelo menos um conceito de parceria quando houver criador do nicho. O vídeo vertical é o formato padrão.

### R9. IA da Meta multiplica vencedores, ideias novas são da casa
As ferramentas de IA generativa da Meta geram tamanhos, fundos e versões em vídeo de uma peça que já venceu, e transformam uma foto de produto em vídeo.
- **Fazer:** use `ads_creative_create_image_variations` e as variações automáticas só sobre um criativo com resultado provado. Os conceitos novos (ângulo, pessoa, promessa) são escritos por você e pela pessoa, seguindo o perfil.

### R10. Teste WhatsApp Status e Threads
São posicionamentos novos, com custo ainda baixo. O WhatsApp segmenta por país, idioma e canais seguidos, nunca por conversa pessoal.
- **Fazer:** deixe os posicionamentos automáticos incluírem os dois. Toda semana, compare o custo por resultado por posicionamento (`breakdowns: ["publisher_platform", "platform_position"]`) e corte os que custam mais.

### R11. Uns 50 eventos por semana por conjunto
A fase de aprendizado precisa de cerca de 50 eventos de otimização em 7 dias para estabilizar.
- **Conferir:** `learning_stage_info` do conjunto e o volume do evento em `ads_get_dataset_stats`.
- **Fazer:** junte conjuntos pequenos em menos conjuntos, maiores. Se o orçamento não paga 50 do evento final por semana, otimize um passo antes (cadastro, início de teste, add to cart, lead qualificado) e suba de evento quando o volume chegar.

## 2. Modos de trabalho

### Fundação (produto novo, antes do primeiro anúncio)
Para um produto que ainda não anuncia. Termina quando a auditoria de R2 e R3 dá **ok**.
1. **Perfil.** Crie o `meta-ads.md` com a pessoa (seção 0).
2. **Conta e ativos.** Conta de anúncios ativa e com forma de pagamento (`ads_get_ad_accounts`), Página e Instagram ligados. Dataset novo com `ads_dataset_create` (com ok) ou reaproveite o que já existe.
3. **Mapa de eventos.** Liste o funil do produto, do primeiro clique ao dinheiro, e escolha um evento padrão para cada passo (tabela da seção 5). Marque qual sai do navegador e qual sai do servidor: o que acontece fora do navegador (cobrança recorrente, webhook de pagamento, lead aprovado pelo comercial) **só** sai do servidor.
4. **Pixel no site.** Carrega só com o consentimento de cookies (LGPD). Para e apaga `_fbp` e `_fbc` quando a pessoa retira o consentimento. Não manda dado pessoal na URL nem nos parâmetros. Guarde o `fbclid` da página de entrada para montar o `fbc` quando o cookie não existir.
5. **API de Conversões no backend.** Envio fora da requisição do usuário (fila ou thread), com timeout curto. Falha da Meta vira log sem dado pessoal. `event_id` determinístico, igual ao do Pixel quando o evento sai dos dois. E-mail e telefone normalizados e em SHA-256, `external_id` em hash, e `fbp`, `fbc`, IP e user agent crus, guardados no checkout ou no cadastro. Um `test_event_code` por variável de ambiente, para conferir na aba "Testar eventos". O token fica no cofre de segredos, nunca no repositório.
6. **Conferência.** Dispare um evento de teste e confira com `ads_get_dataset_stats` (`event_source: SERVER_ONLY`) e `ads_get_dataset_details` (`server_last_fired_time` com data de hoje). Depois de uns dias de tráfego real, confira o EMQ em `ads_get_dataset_quality`.

Mudanças de código seguem o fluxo do repositório (branch, testes, PR). Esta skill só define o que medir e como conferir.

### Auditoria (só leitura)
Para "como está a conta", "por que não entrega", "estamos fazendo o certo?". Rode as conferências de R1 a R11 e devolva uma tabela:

| Regra | Situação | Evidência (campo e valor) | Próximo passo |
|---|---|---|---|

Situação é **ok**, **parcial**, **não** ou **não se aplica**. Comece pela medição (R2 e R3): sem evento chegando, o resto não tem como funcionar.

### Plano de campanha (só leitura)
Entregue antes de criar qualquer coisa:
1. Objetivo, evento de otimização e por quê (R3 e R11, com o volume esperado por semana e o orçamento que isso exige).
2. Estrutura: o mínimo de campanhas e conjuntos (R11), público aberto (R4) e Advantage+ (R5).
3. A matriz de conceitos (seção 3).
4. Orçamento diário, período de teste e critério de corte, por exemplo "pausa o conceito com custo por resultado 2x acima da média depois de X eventos".
5. A lista de cada ação que gasta dinheiro, para o ok da pessoa.

### Criação (com ok)
1. Imagens e vídeos: `ads_create_upload_url` ou `ads_creative_upload_local_image`, depois `ads_finalize_upload`. Registre os hashes no projeto.
2. Criativos com `ads_create_creative`: um por conceito, com as proporções 4:5, 9:16 e 1:1 e o link com UTM do perfil.
3. `ads_create_campaign`, depois `ads_create_ad_set`, depois `ads_create_ad`, **todos pausados**.
4. `ads_get_ad_preview` de cada anúncio. Mostre à pessoa e peça o ok para ativar (`ads_activate_entity`).

### Revisão semanal (só leitura, mudanças com ok)
- Entrega e aprendizado: `learning_stage_info`, `delivery_sub_status`.
- Custo por resultado por conceito e por posicionamento (R10).
- Fadiga: frequência subindo e CTR caindo, mais `creative_fatigued_ads` na conta.
- Medição: eventos de servidor chegando, EMQ, diferença entre o que a Meta conta e o que o banco do produto registra.
- Saída: o que pausar, o que multiplicar com a IA da Meta (R9) e quais conceitos novos escrever. Cada mudança vira uma proposta com o ok pendente.

## 3. Matriz de conceitos

Monte de 5 a 10 linhas, cada uma diferente das outras em pelo menos duas colunas:

| # | Comprador específico (R6) | Ângulo | Pessoa na câmera | Formato | Primeiros 3 s (R7) | Parceria? (R8) |
|---|---|---|---|---|---|---|

- **Ângulos:** dor, demonstração, prova (depoimento ou número), objeção respondida, comparação com o jeito atual, bastidor, oferta.
- **Pessoa:** fundador, cliente real, criador do nicho, ninguém (só o produto em tela).
- **Formatos:** Reels 9:16, carrossel, imagem 4:5, vídeo curto de tela.

Toda linha respeita as regras de conteúdo do perfil. Prefira vídeo vertical quando houver como gravar.

## 4. Registro

Cada criação ou mudança aprovada vai para o arquivo de registro que o perfil indicar: data, o que mudou, ids, valor e quem aprovou. A próxima revisão compara com esse registro.

## 5. Por tipo de produto

O método é o mesmo. O que muda é o funil, o evento de otimização e o que costuma travar.

| Tipo | Funil e eventos padrão | Otimize para (começo → depois) | Atenção |
|---|---|---|---|
| SaaS com teste grátis | PageView → CompleteRegistration → StartTrial → Subscribe | StartTrial ou CompleteRegistration → Subscribe | O Subscribe sai do webhook de cobrança, só pelo servidor. Com pouco volume, fique no StartTrial (R11). |
| SaaS sem teste (venda direta) | PageView → CompleteRegistration → InitiateCheckout → Subscribe ou Purchase | InitiateCheckout → Subscribe | Mande o valor e a moeda para a Meta otimizar por valor quando houver volume. |
| SaaS B2B, com demonstração | PageView → Lead → Schedule → evento "lead qualificado" (personalizado) | Lead → lead qualificado | Mande o lead qualificado pelo servidor quando o comercial aprovar, senão a Meta aprende a trazer curioso. |
| E-commerce | ViewContent → AddToCart → InitiateCheckout → Purchase | AddToCart → Purchase | Catálogo e anúncios dinâmicos (`ads_catalog_*`). Valor em todo Purchase. |
| App | Instalação → evento de ativação → compra no app | Instalação com evento → compra | SDK ou MMP. Campanha de app antiga não é mais criada pela API (R5). |
| Geração de lead (formulário da Meta) | Lead no formulário → contato feito → cliente | Lead → lead qualificado (CRM) | A Página precisa aceitar os termos de lead ads. Devolva o status do CRM para a Meta. |
| Saúde, finanças e outras categorias sensíveis | O mesmo funil do tipo acima | Evento personalizado no lugar do Purchase ou do Lead, se a Meta bloquear o padrão | Confira se o dataset tem eventos restritos. As regras de conteúdo do perfil são mais rígidas. Categorias especiais (crédito, emprego, moradia, política) limitam o público. |

Se o produto não couber em nenhuma linha, monte o funil do zero na Fundação, passo 3, e registre no perfil.
