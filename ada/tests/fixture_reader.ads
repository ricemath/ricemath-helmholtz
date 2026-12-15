--  Test code: the reader of the tab-separated fixture files of
--  tests/fixtures/ and the bound of the replay.

with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader is

   --  Raised for a bad row. The message names the file and the line.
   Fixture_Error : exception;

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive,
        String_Vectors.Vector,
        String_Vectors."=");

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Lines that start with '#' are comments. The first other line holds
   --  the column names. Every row must have as many fields as the header.
   function Read (Path : String) return Table;

   --  The number of a field. A dash is an absent value: Absent is True.
   procedure Parse
     (Field : String; Value : out Long_Float; Absent : out Boolean);

   --  The bound of a fixture row: |Y - O| <= K * Eps * Scale. A row with
   --  Scale 0 must give exactly O.
   function Within (Y, O, Scale, K, Eps : Long_Float) return Boolean;

end Fixture_Reader;
