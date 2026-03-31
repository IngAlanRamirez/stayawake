# StayAwake Core Specification

## Purpose

Definir el comportamiento funcional del MVP para evitar inactividad del sistema con control explícito del usuario, bajo consumo y operación con bandeja en Linux, macOS y Windows.

## Requirements

### Requirement: Keep-Awake Control

The system MUST permitir activar y desactivar el modo keep-awake desde la interfaz principal y desde la bandeja.

#### Scenario: Activar desde UI

- GIVEN la app está abierta y el estado es OFF
- WHEN el usuario activa el toggle principal
- THEN el estado cambia a ON
- AND la app refleja visualmente que keep-awake está activo

#### Scenario: Desactivar desde bandeja

- GIVEN keep-awake está ON y la app está en bandeja
- WHEN el usuario selecciona "Desactivar" en el menú de bandeja
- THEN el estado cambia a OFF
- AND el estado en la UI se sincroniza al reabrir la ventana

### Requirement: System Tray Lifecycle

The system SHALL ejecutarse en segundo plano con icono de bandeja y ofrecer acciones de mostrar/ocultar ventana, activar/desactivar, y salir.

#### Scenario: Ocultar y restaurar

- GIVEN la ventana principal está visible
- WHEN el usuario minimiza o cierra según preferencia "minimizar a bandeja"
- THEN la app permanece activa en bandeja
- AND el usuario puede restaurar la ventana desde el icono de bandeja

#### Scenario: Salida explícita

- GIVEN la app está corriendo en bandeja
- WHEN el usuario selecciona "Salir"
- THEN la aplicación termina el proceso
- AND cualquier aserción/inhibición activa se libera antes de cerrar

### Requirement: Preferences Persistence

The system MUST persistir las preferencias básicas del usuario entre reinicios (al menos estado inicial y comportamiento de minimizar a bandeja).

#### Scenario: Persistencia de preferencias

- GIVEN el usuario configura preferencias y cierra la app
- WHEN inicia de nuevo la aplicación
- THEN las preferencias se cargan automáticamente
- AND la UI muestra los valores persistidos

#### Scenario: Configuración inválida

- GIVEN el archivo de preferencias está corrupto o incompleto
- WHEN la app inicia
- THEN la app usa valores por defecto seguros
- AND informa el error de forma no bloqueante

### Requirement: Resource Efficiency

The system SHOULD minimizar uso de CPU y batería durante keep-awake, y MUST NOT usar polling agresivo ni simulación continua de entrada.

#### Scenario: Operación estable

- GIVEN keep-awake está ON por un periodo extendido
- WHEN no hay interacción del usuario
- THEN la app mantiene estado activo sin ciclos de alta frecuencia
- AND no degrada perceptiblemente la experiencia del sistema

#### Scenario: Liberación inmediata

- GIVEN keep-awake está ON
- WHEN el usuario desactiva la función o sale de la app
- THEN la inhibición/aserción se libera de inmediato
- AND el sistema vuelve a su política normal de inactividad

### Requirement: Cross-Platform Behavior

The system SHALL soportar Linux, macOS y Windows con una interfaz funcional equivalente; detalles internos por plataforma MAY variar.

#### Scenario: Fallback en Linux

- GIVEN el mecanismo primario de inhibición no está disponible en Linux
- WHEN el usuario intenta activar keep-awake
- THEN la app aplica el fallback definido o reporta fallo controlado
- AND muestra un mensaje accionable al usuario

#### Scenario: Divergencia por plataforma

- GIVEN diferencias técnicas entre SO
- WHEN se ejecuta la misma acción funcional (activar/desactivar)
- THEN el resultado observable para el usuario es consistente
- AND la app registra internamente la ruta de plataforma usada
