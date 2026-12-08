# meta-ads-playbook

Faz o agente planejar, criar, auditar e acompanhar anúncios da Meta pelo MCP `meta-ads`. Ele segue 11 regras sobre como a entrega da Meta funciona hoje: o criativo escolhe o público, as conversões vão pelo servidor, a otimização é pelo evento que dá dinheiro, o público fica aberto com Advantage+ e cada conjunto precisa de uns 50 eventos por semana.

## Instalar

```sh
npx skills add FelipeOFF/skills --skill meta-ads-playbook
```

Requisito: o MCP `meta-ads` conectado à conta de anúncios.

## Como funciona

- **Perfil do projeto.** A skill é genérica. A conta, o dataset, os eventos, a oferta e o que os anúncios podem prometer ficam num `meta-ads.md` dentro do projeto. Na primeira vez, o agente cria esse arquivo a partir de [`references/perfil-modelo.md`](references/perfil-modelo.md).
- **Cinco modos:**
  - **fundação**, para um produto que ainda não anuncia, com conta, Pixel com consentimento, API de Conversões e mapa de eventos;
  - **auditoria**, que é só leitura e devolve uma tabela com a situação de cada regra;
  - **plano de campanha**, também só leitura;
  - **criação**, com cada peça criada pausada;
  - **revisão semanal**.
- **Guarda-corpos.** Tudo que gasta dinheiro ou publica pede o ok da pessoa, uma ação por vez. Campanha, conjunto e anúncio nascem pausados.

## Exemplos

- "Audita a conta de anúncios: estamos fazendo o que a Meta premia hoje?"
- "Monta o plano da primeira campanha, com R$ 50 por dia."
- "Escreve 6 conceitos de criativo para donos de academia."
- "Prepara a medição do produto novo antes do primeiro anúncio."
- "Revisão da semana: o que pausar e o que multiplicar?"

## Fontes

As regras resumem material de mercado de 2025 e 2026 sobre o Andromeda, o GEM, o Advantage+, a API de Conversões e os posicionamentos novos, além da documentação da Meta. Os percentuais citados nesse material servem de direção. O que decide é o que a conta mede.
