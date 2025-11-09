import io.Source.fromFile
@main def main(): Unit =
  val f: Int = puzzle1()
  println(s"Puzzle 1 output: ${f}")

def puzzle1(): Int =
  fromFile("./input1.txt").mkString.foldLeft(0) { (f, c) => f + (if c == '(' then 1 else if c == ')' then - 1 else 0)
  }
  
  

