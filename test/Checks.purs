module Test.Checks where

import Prelude

import Effect (Effect)
import Effect.Class.Console as Class
import Effect.Console as Console
import Test.Assert (assertEqual)

foreign import scenario :: Int
foreign import replay :: (Unit -> Effect Unit) -> Effect Unit
foreign import sleep :: Int -> Effect Unit

run :: Effect Unit
run = case scenario of
  1 -> do
    Console.log "direct log"
    Console.info "direct info"
    Console.debug "direct debug"
    Console.warn "direct warn"
    Console.error "direct error"
    Console.logShow 42
    Console.infoShow true
    Console.debugShow "direct show"
    Console.warnShow false
    Console.errorShow 7
    Class.log "class log"
    Class.info "class info"
    Class.debug "class debug"
    Class.warn "class warn"
    Class.error "class error"
    Class.logShow 43
    Class.infoShow false
    Class.debugShow "class show"
    Class.warnShow true
    Class.errorShow 8
    Console.group "multiline"
    Console.log "a\n\nb\n"
    Console.warn "c\nd"
    Console.error ""
    Console.groupEnd
    Console.groupEnd
    Console.log "unindented"
  2 -> do
    Console.log "before construction"
    replay (\_ -> Console.log "deferred")
    replay (\_ -> Console.grouped "replayed" (Console.log "inside"))
    result <- Class.grouped "value" (pure 42)
    assertEqual { actual: result, expected: 42 }
    Console.logShow result
  3 -> do
    Console.group "timers"
    Console.time "first"
    sleep 25
    Console.timeLog "first"
    Console.time "first"
    sleep 25
    Class.timeLog "first"
    Class.time "second"
    sleep 10
    Class.timeEnd "second"
    Console.timeEnd "first"
    Console.timeLog "first"
    Class.timeEnd "first"
    Class.time "first"
    Console.timeEnd "first"
    Console.groupEnd
  4 -> do
    Console.group "clear"
    Console.log "before"
    Console.clear
    Console.log "after"
    Console.groupEnd
    Class.clear
  _ -> assertEqual { actual: scenario, expected: 0 }
